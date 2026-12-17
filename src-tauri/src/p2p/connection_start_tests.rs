//! A fake CLI over an in-memory config. Real shapes, seen against the bundled v0.1.0 daemon:
//! `config get listen.addresses` prints the bare JSON value (`["quic://0.0.0.0:24392",...]`);
//! `config set <path> <json>` prints `{"ok":true}`; an uninitialised profile exits 6 with
//! `{"error":{"exitCode":6,"kind":"not_initialized","message":"..."}}` on stdout; an invalid
//! value exits 8 with `{"error":{"exitCode":8,"kind":"invalid","message":"..."}}`.

use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;

use super::*;
use crate::p2p::connection_settings::DEFAULT_STUN_SERVERS;
use crate::p2p::process::StartedInfo;
use crate::p2p::supervisor_types::Process;

#[derive(Default)]
struct Config {
    ready: bool,
    values: HashMap<String, Value>,
    log: Vec<String>,
    refuse: Vec<&'static str>,
}

#[derive(Default)]
struct FakeCli(Mutex<Config>);

fn reply(code: i32, text: &str) -> Result<(Option<i32>, String), String> {
    Ok((Some(code), text.to_owned()))
}

impl Cli for FakeCli {
    fn run<'a>(&'a self, args: &'a [String]) -> Fut<'a, Result<(Option<i32>, String), String>> {
        let mut c = self.0.lock().unwrap_or_else(|e| e.into_inner());
        c.log.push(args.join(" "));
        let word = |i: usize| args.get(i).map_or("", String::as_str);
        let result = match (word(0), word(1)) {
            ("init", _) => {
                c.ready = true;
                c.values.insert(
                    "listen.addresses".into(),
                    json!(["quic://0.0.0.0:24392", "tcp://0.0.0.0:24392"]),
                );
                reply(0, "{}")
            }
            _ if !c.ready => reply(
                6,
                r#"{"error":{"exitCode":6,"kind":"not_initialized","message":"profile is not initialized"}}"#,
            ),
            ("config", "get") => {
                let value = c.values.get(word(2)).cloned().unwrap_or(json!([]));
                reply(0, &value.to_string())
            }
            ("config", "set") if c.refuse.contains(&word(2)) => reply(
                8,
                r#"{"error":{"exitCode":8,"kind":"invalid","message":"bad value"}}"#,
            ),
            ("config", "set") => {
                let value = serde_json::from_str(word(3)).unwrap_or(Value::Null);
                c.values.insert(word(2).to_owned(), value);
                reply(0, r#"{"ok":true}"#)
            }
            _ => reply(2, "?"),
        };
        Box::pin(async move { result })
    }
}

impl FakeCli {
    fn with(values: &[(&str, Value)]) -> Self {
        let cli = FakeCli::default();
        if let Ok(mut c) = cli.0.lock() {
            c.ready = true;
            c.values = values
                .iter()
                .map(|(k, v)| ((*k).to_owned(), v.clone()))
                .collect();
        }
        cli
    }

    fn sets(&self) -> Vec<String> {
        let c = self.0.lock().unwrap_or_else(|e| e.into_inner());
        c.log
            .iter()
            .filter(|l| l.starts_with("config set"))
            .cloned()
            .collect()
    }

    fn value(&self, path: &str) -> Value {
        let c = self.0.lock().unwrap_or_else(|e| e.into_inner());
        c.values.get(path).cloned().unwrap_or(Value::Null)
    }
}

fn v6_ok(_: u16) -> Result<Ipv6Addr, Ipv6Unavailable> {
    Ok("2001:db8::1".parse().unwrap_or(Ipv6Addr::UNSPECIFIED))
}

fn v6_no(_: u16) -> Result<Ipv6Addr, Ipv6Unavailable> {
    Err(Ipv6Unavailable::NoAddress)
}

fn four(port: u16) -> Value {
    json!(listen_addresses(port, true))
}

#[tokio::test]
async fn a_fresh_profile_is_initialised_once_then_the_keys_are_set() {
    let cli = FakeCli::default();
    let plan = prepare(&cli, &ConnectionSettings::defaults(), "PC", v6_ok).await;
    let log = cli.0.lock().map(|c| c.log.clone()).unwrap_or_default();
    assert_eq!(
        log.iter()
            .filter(|l| l.starts_with("init --name PC"))
            .count(),
        1
    );
    assert_eq!(cli.value("listen.addresses"), four(24392));
    assert_eq!(cli.value("nat.stunServers"), json!(DEFAULT_STUN_SERVERS));
    assert_eq!(plan.port, Some(24392));
    assert!(plan.ipv6_listeners && plan.warnings.is_empty());
    assert_eq!(plan.signature.stun.len(), 3);
}

#[tokio::test]
async fn an_existing_v6_list_is_rebuilt_never_accumulated() {
    let mut six = four(5000).as_array().cloned().unwrap_or_default();
    six.extend([json!("quic://[::]:5000"), json!("tcp://[::]:5000")]);
    let cli = FakeCli::with(&[("listen.addresses", json!(six))]);
    let plan = prepare(&cli, &ConnectionSettings::defaults(), "PC", v6_ok).await;
    assert_eq!(cli.value("listen.addresses"), four(5000));
    assert_eq!(plan.signature.listen.len(), 4);
    let mut off = ConnectionSettings::defaults();
    off.ipv6 = false;
    let plan = prepare(&cli, &off, "PC", v6_ok).await;
    assert_eq!(
        cli.value("listen.addresses"),
        json!(listen_addresses(5000, false))
    );
    assert!(!plan.ipv6_listeners);
    assert_eq!(plan.ipv6, Ipv6Runtime::Off);
}

#[tokio::test]
async fn only_keys_that_differ_are_set() {
    let defaults = ConnectionSettings::defaults();
    let cli = FakeCli::with(&[
        ("listen.addresses", four(7)),
        ("nat.stunServers", json!(defaults.stun_servers)),
    ]);
    prepare(&cli, &defaults, "PC", v6_ok).await;
    assert!(cli.sets().is_empty(), "{:?}", cli.sets());
    let mut changed = defaults;
    changed.relays = vec!["dynamic+https://r.example.org/endpoint".to_owned()];
    prepare(&cli, &changed, "PC", v6_ok).await;
    assert_eq!(cli.sets().len(), 1);
    assert!(cli.sets()[0].starts_with("config set relays "));
}

#[tokio::test]
async fn a_failed_probe_gives_two_listeners_and_records_why() {
    let cli = FakeCli::with(&[("listen.addresses", four(9))]);
    let plan = prepare(&cli, &ConnectionSettings::defaults(), "PC", v6_no).await;
    assert_eq!(
        cli.value("listen.addresses"),
        json!(listen_addresses(9, false))
    );
    assert!(!plan.ipv6_listeners);
    assert_eq!(
        plan.ipv6,
        Ipv6Runtime::Unavailable(Ipv6Unavailable::NoAddress)
    );
}

#[tokio::test]
async fn a_failing_set_is_a_warning_and_the_old_value_stays_in_force() {
    let cli = FakeCli::with(&[
        ("listen.addresses", four(9)),
        ("nat.stunServers", json!(["old.example.org:1"])),
    ]);
    if let Ok(mut c) = cli.0.lock() {
        c.refuse = vec!["nat.stunServers"];
    }
    let plan = prepare(&cli, &ConnectionSettings::defaults(), "PC", v6_ok).await;
    assert!(plan.warnings.iter().any(|w| w.contains("nat.stunServers")));
    assert_eq!(plan.signature.stun, ["old.example.org:1"]);
    assert_eq!(cli.value("nat.stunServers"), json!(["old.example.org:1"]));
}

#[tokio::test]
async fn an_unparsable_port_leaves_listen_untouched() {
    let odd = json!(["quic://127.0.0.1:99", "tcp://0.0.0.0:notaport"]);
    let cli = FakeCli::with(&[("listen.addresses", odd.clone())]);
    let plan = prepare(&cli, &ConnectionSettings::defaults(), "PC", v6_ok).await;
    assert_eq!(cli.value("listen.addresses"), odd);
    assert_eq!(plan.port, None);
    assert!(!plan.warnings.is_empty() && !plan.ipv6_listeners);
}

#[test]
fn the_port_is_the_first_ipv4_quic_or_tcp_listener() {
    let all = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        port_of(&all(&["quic://[::]:1", "tcp://0.0.0.0:22"])),
        Some(22)
    );
    assert_eq!(
        port_of(&all(&["quic://0.0.0.0:0", "quic://0.0.0.0:abc"])),
        None
    );
    assert_eq!(port_of(&[]), None);
}

#[path = "connection_retry_tests.rs"]
mod retry;

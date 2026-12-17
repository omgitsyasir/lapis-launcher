//! Checks what the user typed before it is saved: STUN servers, discovery servers and relays.
//! The daemon validates again, but its message would arrive after a restart. Parsed by hand
//! with std; no URL crate. Syncthing's public infrastructure is never allowed, even typed by
//! hand, and a `token=` value never appears in a message.

use std::net::Ipv6Addr;

use lapis_engine::EngineError;

use super::connection_settings::ConnectionSettings;
use crate::library_edit::error;

const MAX_ENTRIES: usize = 8;
const MAX_ENTRY_CHARS: usize = 300;
const MAX_CAP: u64 = 1_000_000_000;

/// Trims and de-duplicates every list and returns the first problem as `p2p.connection-invalid`.
pub fn validate(settings: &ConnectionSettings) -> Result<ConnectionSettings, EngineError> {
    let mut clean = settings.clone();
    clean.stun_servers = list("STUN server", &settings.stun_servers, stun_problem)?;
    clean.discovery_servers = list(
        "Discovery server",
        &settings.discovery_servers,
        discovery_problem,
    )?;
    clean.relays = list("Relay", &settings.relays, relay_problem)?;
    let cap = settings.relay_max_bytes_per_sec;
    if cap > MAX_CAP {
        return Err(invalid(format!(
            "The relay cap {cap} is too high: use 0 (unlimited) or 1 to {MAX_CAP} bytes per second."
        )));
    }
    Ok(clean)
}

fn invalid(message: String) -> EngineError {
    error("p2p.connection-invalid", &message)
}

type Check = fn(&str) -> Option<String>;

fn list(kind: &str, items: &[String], check: Check) -> Result<Vec<String>, EngineError> {
    let mut out: Vec<String> = Vec::new();
    for item in items.iter().map(|i| i.trim()).filter(|i| !i.is_empty()) {
        if out.iter().any(|seen| seen.eq_ignore_ascii_case(item)) {
            continue;
        }
        let shown = masked(item);
        if item.chars().count() > MAX_ENTRY_CHARS {
            return Err(invalid(format!(
                "{kind} \"{shown}\" is longer than {MAX_ENTRY_CHARS} characters."
            )));
        }
        if let Some(problem) = check(item) {
            return Err(invalid(format!("{kind} \"{shown}\" {problem}.")));
        }
        out.push(item.to_owned());
    }
    if out.len() > MAX_ENTRIES {
        return Err(invalid(format!(
            "At most {MAX_ENTRIES} entries are allowed for {}.",
            kind.to_lowercase()
        )));
    }
    Ok(out)
}

/// The entry with every `token=` value replaced, so messages and logs never carry a secret.
pub fn masked(entry: &str) -> String {
    let mut out = String::new();
    let mut rest = entry;
    while let Some(at) = rest.find("token=") {
        let start = at + "token=".len();
        out.push_str(&rest[..start]);
        out.push_str("...");
        // A URL ends a value at `&`; a daemon message also at whitespace or a quote.
        let end = rest[start..]
            .find(|c: char| c == '&' || c == '"' || c == '\'' || c.is_whitespace())
            .map_or(rest.len(), |o| start + o);
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

/// `host`, `host:port` or `[v6]:port` split into host and optional port text.
fn split_host(authority: &str) -> Result<(&str, Option<&str>), String> {
    if let Some(rest) = authority.strip_prefix('[') {
        let (inner, after) = rest.split_once(']').ok_or("has an unclosed [")?;
        if inner.parse::<Ipv6Addr>().is_err() {
            return Err("has an invalid IPv6 address".to_owned());
        }
        return match after {
            "" => Ok((inner, None)),
            _ => after
                .strip_prefix(':')
                .map(|port| (inner, Some(port)))
                .ok_or_else(|| "has text after the IPv6 address".to_owned()),
        };
    }
    match authority.rsplit_once(':') {
        Some((host, _)) if host.contains(':') => Err("has an unbracketed IPv6 address".to_owned()),
        Some((host, port)) => Ok((host, Some(port))),
        None => Ok((authority, None)),
    }
}

fn host_problem(host: &str, bracketed: bool) -> Option<&'static str> {
    let name = !host.is_empty()
        && !host.starts_with(['.', '-'])
        && !host.ends_with(['.', '-'])
        && !host.contains("..")
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'));
    if bracketed || name {
        None
    } else {
        Some("has an invalid host name")
    }
}

fn port_problem(port: &str) -> Option<&'static str> {
    match port.parse::<u16>() {
        Ok(1..) => None,
        _ => Some("has a port outside 1 to 65535"),
    }
}

/// Checks `host[:port]`; `port_required` makes a missing port a problem. Returns the host.
fn authority_problem(authority: &str, port_required: bool) -> Result<String, String> {
    if authority.contains('@') {
        return Err("must not contain a user name or password".to_owned());
    }
    let (host, port) = split_host(authority)?;
    let bracketed = authority.starts_with('[');
    if let Some(problem) = host_problem(host, bracketed) {
        return Err(problem.to_owned());
    }
    match port {
        Some(port) => match port_problem(port) {
            Some(problem) => Err(problem.to_owned()),
            None => Ok(host.to_ascii_lowercase()),
        },
        None if port_required => Err("needs a port".to_owned()),
        None => Ok(host.to_ascii_lowercase()),
    }
}

/// Syncthing's public servers must never be used.
fn syncthing(host: &str) -> bool {
    host == "syncthing.net" || host.ends_with(".syncthing.net")
}

fn plain(entry: &str) -> Option<&'static str> {
    entry
        .chars()
        .any(|c| c.is_whitespace() || c.is_control())
        .then_some("must not contain spaces")
}

fn stun_problem(entry: &str) -> Option<String> {
    if let Some(problem) = plain(entry) {
        return Some(problem.to_owned());
    }
    if entry.contains("://") || entry.contains('/') || entry.contains('?') {
        return Some("must be host:port, with no scheme or path".to_owned());
    }
    authority_problem(entry, true).err()
}

/// Splits `scheme://authority/rest`, returning the authority and what follows it.
fn after_scheme<'a>(entry: &'a str, scheme: &str) -> Result<(&'a str, &'a str), String> {
    let rest = entry
        .strip_prefix(scheme)
        .ok_or_else(|| format!("must start with {scheme}"))?;
    let end = rest.find(['/', '?']).unwrap_or(rest.len());
    Ok((&rest[..end], &rest[end..]))
}

/// The value of the `id` query parameter, when it is there and not empty.
fn has_id(tail: &str) -> bool {
    tail.split_once('?').is_some_and(|(_, query)| {
        query
            .split('&')
            .any(|pair| pair.strip_prefix("id=").is_some_and(|id| !id.is_empty()))
    })
}

fn discovery_problem(entry: &str) -> Option<String> {
    if let Some(problem) = plain(entry) {
        return Some(problem.to_owned());
    }
    let (authority, tail) = match after_scheme(entry, "https://") {
        Ok(parts) => parts,
        Err(e) => return Some(format!("{e} (https)")),
    };
    match authority_problem(authority, false) {
        Err(e) => return Some(e),
        Ok(host) if syncthing(&host) => return Some(syncthing_message()),
        Ok(_) => {}
    }
    if !tail.starts_with('/') {
        return Some("needs a path, like https://host/?id=<server DeviceID>".to_owned());
    }
    (!has_id(tail)).then(|| "needs ?id=<server DeviceID>".to_owned())
}

fn relay_problem(entry: &str) -> Option<String> {
    if let Some(problem) = plain(entry) {
        return Some(problem.to_owned());
    }
    let dynamic = entry.starts_with("dynamic+https://");
    let scheme = if dynamic {
        "dynamic+https://"
    } else {
        "relay://"
    };
    let (authority, tail) = match after_scheme(entry, scheme) {
        Ok(parts) => parts,
        Err(_) => {
            return Some("must be relay://host:port/?id=<DeviceID> or dynamic+https://host".into())
        }
    };
    match authority_problem(authority, !dynamic) {
        Err(e) => return Some(e),
        Ok(host) if syncthing(&host) => return Some(syncthing_message()),
        Ok(_) => {}
    }
    if dynamic || has_id(tail) {
        None
    } else {
        Some("needs ?id=<relay DeviceID>".to_owned())
    }
}

fn syncthing_message() -> String {
    "uses Syncthing's public servers, which Lapis never uses".to_owned()
}

#[cfg(test)]
#[path = "connection_validate_tests.rs"]
mod tests;

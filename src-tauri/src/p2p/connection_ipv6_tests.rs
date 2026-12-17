use std::io;

use super::*;

struct Fake {
    route: Option<Ipv6Addr>,
    bind_ok: bool,
}

impl Ipv6Ops for Fake {
    fn bind_probe(&self, _: u16) -> io::Result<()> {
        if self.bind_ok {
            Ok(())
        } else {
            Err(io::Error::other("in use"))
        }
    }

    fn route_probe(&self) -> io::Result<Ipv6Addr> {
        self.route.ok_or_else(|| io::Error::other("unreachable"))
    }
}

fn ops(route: &str, bind_ok: bool) -> Fake {
    Fake {
        route: route.parse().ok(),
        bind_ok,
    }
}

#[test]
fn the_listen_list_keeps_ipv4_first_and_adds_v6_on_the_same_port() {
    assert_eq!(
        listen_addresses(31337, false),
        ["quic://0.0.0.0:31337", "tcp://0.0.0.0:31337"]
    );
    assert_eq!(
        listen_addresses(31337, true),
        [
            "quic://0.0.0.0:31337",
            "tcp://0.0.0.0:31337",
            "quic://[::]:31337",
            "tcp://[::]:31337"
        ]
    );
}

#[test]
fn a_missing_stack_or_a_non_global_address_is_no_address() {
    let none = Fake {
        route: None,
        bind_ok: true,
    };
    assert_eq!(probe(&none, 1), Err(Ipv6Unavailable::NoAddress));
    for local in ["::1", "fe80::1", "fd00::1", "::", "fc00::5"] {
        assert_eq!(
            probe(&ops(local, true), 1),
            Err(Ipv6Unavailable::NoAddress),
            "{local}"
        );
    }
}

#[test]
fn a_global_address_needs_a_good_bind() {
    assert_eq!(
        probe(&ops("2001:db8::1", false), 1),
        Err(Ipv6Unavailable::BindFailed)
    );
    assert_eq!(
        probe(&ops("2001:db8::1", true), 1),
        Ok("2001:db8::1".parse().unwrap_or(Ipv6Addr::UNSPECIFIED))
    );
    assert!(route_only(&ops("2001:db8::1", false)).is_ok());
}

#[test]
fn the_codes_match_the_documented_reasons() {
    assert_eq!(Ipv6Unavailable::NoAddress.as_code(), "no-address");
    assert_eq!(Ipv6Unavailable::BindFailed.as_code(), "bind-failed");
    assert_eq!(Ipv6Unavailable::DaemonRefused.as_code(), "daemon-refused");
}

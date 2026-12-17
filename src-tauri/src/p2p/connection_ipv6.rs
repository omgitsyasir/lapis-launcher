//! IPv6 detection for the daemon's listen list (std only).
//!
//! Why two probes. The route probe tells a host that merely has the IPv6 stack (every modern
//! OS) from one with a usable global address, so we never open listeners nothing can reach.
//! The bind probe on the real port predicts the one failure that stops the v0.1.0 daemon (it
//! exits at startup when a listener cannot bind). Either alone is wrong: a stack-only check
//! opens useless listeners, and a route-only check can pass and then fail to bind.
//!
//! REMOVE `probe`, the bind probe and the single retry (in `prod.rs` and `connection_start.rs`)
//! once the pin reaches p2p v0.2.0 (contract p2p-v0.2.0.md A8: failed listeners are skipped
//! and reported as `listenErrors`). Keep `listen_addresses`.

use std::io;
use std::net::{Ipv6Addr, SocketAddr, SocketAddrV6, TcpListener, UdpSocket};

/// The listen list for the daemon: IPv4 first, then (when `ipv6`) `[::]` on the same port.
/// `0.0.0.0:P` and `[::]:P` coexist because the daemon sets IPV6_V6ONLY.
pub fn listen_addresses(port: u16, ipv6: bool) -> Vec<String> {
    let mut all = vec![
        format!("quic://0.0.0.0:{port}"),
        format!("tcp://0.0.0.0:{port}"),
    ];
    if ipv6 {
        all.push(format!("quic://[::]:{port}"));
        all.push(format!("tcp://[::]:{port}"));
    }
    all
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ipv6Unavailable {
    /// No global unicast address and route.
    NoAddress,
    /// The probe could not bind `[::]` on the daemon's port.
    BindFailed,
    /// The daemon exited at startup with the IPv6 listeners and started without them.
    DaemonRefused,
}

impl Ipv6Unavailable {
    pub fn as_code(self) -> &'static str {
        match self {
            Self::NoAddress => "no-address",
            Self::BindFailed => "bind-failed",
            Self::DaemonRefused => "daemon-refused",
        }
    }
}

pub trait Ipv6Ops {
    /// Binds a UDP socket and a TCP listener to `[::]:port`, then drops both.
    fn bind_probe(&self, port: u16) -> io::Result<()>;
    /// The local address the OS would use to reach a global IPv6 address.
    fn route_probe(&self) -> io::Result<Ipv6Addr>;
}

pub struct StdOps;

impl Ipv6Ops for StdOps {
    fn bind_probe(&self, port: u16) -> io::Result<()> {
        let at = SocketAddr::V6(SocketAddrV6::new(Ipv6Addr::UNSPECIFIED, port, 0, 0));
        let _udp = UdpSocket::bind(at)?;
        let _tcp = TcpListener::bind(at)?;
        Ok(())
    }

    fn route_probe(&self) -> io::Result<Ipv6Addr> {
        let socket = UdpSocket::bind("[::]:0")?;
        // A UDP connect sends nothing: it only asks the OS for a route.
        socket.connect("[2001:4860:4860::8888]:53")?;
        match socket.local_addr()? {
            SocketAddr::V6(v6) => Ok(*v6.ip()),
            SocketAddr::V4(_) => Err(io::Error::other("no IPv6 route")),
        }
    }
}

/// Global unicast is 2000::/3. Written by hand: `Ipv6Addr::is_unicast_global` is unstable.
/// Loopback, link-local, unique-local and unspecified addresses all fail it.
fn is_global(addr: &Ipv6Addr) -> bool {
    addr.segments()[0] & 0xe000 == 0x2000
}

/// The route probe alone, for a running daemon (a bind probe would hit our own listener).
pub fn route_only(ops: &dyn Ipv6Ops) -> Result<Ipv6Addr, Ipv6Unavailable> {
    match ops.route_probe() {
        Ok(addr) if is_global(&addr) => Ok(addr),
        _ => Err(Ipv6Unavailable::NoAddress),
    }
}

/// Route probe, then bind probe on the daemon's port.
pub fn probe(ops: &dyn Ipv6Ops, port: u16) -> Result<Ipv6Addr, Ipv6Unavailable> {
    let addr = route_only(ops)?;
    ops.bind_probe(port)
        .map(|()| addr)
        .map_err(|_| Ipv6Unavailable::BindFailed)
}

#[cfg(test)]
#[path = "connection_ipv6_tests.rs"]
mod tests;

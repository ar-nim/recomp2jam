//! Relay-availability gate for the pre-channel-list notice (#244).
//!
//! The 7.55 reconnect helper (file `0x18c6c0`, VA `0x58c6c0`)
//! selects one of three hardcoded relay hosts and one of two port
//! words before it tries the socket. The channel/planet handlers
//! post the one-OK NORMAL-mode message when that attempt fails
//! (files `0x474eca`/`0x8e340`, string file `0x244d98`). This module
//! is our equivalent probe: it checks the same hosts and ports and
//! tells the boot staging which branch to take. It never opens a
//! relay session; reconnection stays out of scope.

use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

/// Relay hosts, in the exe's address-table order (file
/// `0x24e240`/`0x24e250`/`0x24e260`, `docs/net-protocol.md:38`).
pub const RELAY_HOSTS: [&str; 3] = ["203.238.136.184", "203.238.136.182", "203.238.136.183"];

/// One connect attempt budget. The exe blocks on its socket; the
/// modern client keeps the boot responsive with a bounded probe.
pub const PROBE_TIMEOUT: Duration = Duration::from_millis(120);

/// Probe the exe-pinned relay endpoints on the live boot path.
#[must_use]
pub fn relay_down_now() -> bool {
    let endpoints: Vec<SocketAddr> = RELAY_HOSTS
        .iter()
        .filter_map(|host| host.parse::<std::net::Ipv4Addr>().ok())
        .flat_map(|host| {
            o2jam_net::relay::RELAY_UDP_PORTS
                .iter()
                .map(move |port| SocketAddr::from((host, *port)))
        })
        .collect();
    relay_down_for(&endpoints)
}

/// `true` when no endpoint answers. An empty slice is down: there
/// is no relay to reach. Tests pass local sockets here, so no test
/// needs the public Internet.
#[must_use]
pub fn relay_down_for(endpoints: &[SocketAddr]) -> bool {
    !endpoints
        .iter()
        .any(|address| TcpStream::connect_timeout(address, PROBE_TIMEOUT).is_ok())
}

#[cfg(test)]
mod relay_gate_tests {
    use std::net::{SocketAddr, TcpListener};

    use super::{relay_down_for, PROBE_TIMEOUT};

    /// OPEN DEVIATION: `relay_down_for` probes endpoints with TCP
    /// `TcpStream::connect_timeout` bounded by `PROBE_TIMEOUT` (120 ms).
    /// The exe reconnect helper `FUN_0058c6c0` (VA `0x58c6c0` / file
    /// `0x18c6c0`) picks one of three hosts (`203.238.136.183`, `.182`,
    /// `.184` in table order — `RELAY_HOSTS` in this module lists `.184`
    /// first) and port `0x998f` (39311) or `0x9990` (39312) by event code
    /// (`0x8c201011..15` / `0x19201002..6`), fills an endpoint record via
    /// `FUN_005afaf0`, and schedules a `rand()%50000 + 10000` delay.
    /// `relay_down_now` also feeds `RELAY_UDP_PORTS` (UDP ports) into a
    /// TCP connect probe: that is our bounded modern boot adapter, not
    /// the exe socket logic. This test pins only the local loopback
    /// adapter contract: a listening TCP socket answers so the down
    /// predicate is `false`.
    /// Evidence: ev_ac7d8ef6c1c69f6e889ea2444b8970b84cd86da7d28b5fd5ea7c43b49e62fac2,
    /// ev_29e286b40bd422f07dd3410b8e155d7bff742a3a1f0d57c62f20ef760e140e54.
    /// next evidence step: pin the exe relay socket protocol and timeout
    /// and replace or explicitly re-scope the TCP-to-UDP-port 120 ms boot
    /// probe and host order under #916 (#244).
    #[test]
    fn relay_up_when_a_pinned_style_endpoint_answers() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("local relay listener");
        let address: SocketAddr = listener.local_addr().expect("local relay address");
        assert!(!relay_down_for(&[address]), "listening relay is up");
    }

    /// OPEN DEVIATION: local negative arm of the same TCP connect
    /// adapter contract — after dropping the local `TcpListener`, its
    /// port refuses `connect_timeout` within the 120 ms budget so
    /// `relay_down_for` returns `true`, and `PROBE_TIMEOUT` is pinned
    /// at `120` ms. Neither the TCP connect to `RELAY_UDP_PORTS` UDP
    /// ports nor the 120 ms budget comes from `FUN_0058c6c0` (which
    /// schedules a `rand()%50000` backoff instead).
    /// Evidence: ev_ac7d8ef6c1c69f6e889ea2444b8970b84cd86da7d28b5fd5ea7c43b49e62fac2,
    /// ev_29e286b40bd422f07dd3410b8e155d7bff742a3a1f0d57c62f20ef760e140e54.
    /// next evidence step: pin the exe relay socket protocol and timeout
    /// and replace or explicitly re-scope the bounded TCP-to-UDP probe
    /// under #916 (#244/#348).
    #[test]
    fn relay_down_when_every_pinned_style_endpoint_refuses() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("reserved relay port");
        let address: SocketAddr = listener.local_addr().expect("reserved relay address");
        drop(listener);
        assert!(relay_down_for(&[address]), "refusing relay is down");
        assert_eq!(PROBE_TIMEOUT.as_millis(), 120, "bounded boot probe");
    }
}

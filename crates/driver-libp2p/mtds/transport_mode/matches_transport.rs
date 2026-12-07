use libp2p::Multiaddr;
use libp2p::multiaddr::Protocol;

use crate::plugin;

#[must_use]
pub fn matches_transport(mode: plugin::TransportMode, addr: &Multiaddr) -> bool {
    let is_udp = addr
        .iter()
        .any(|protocol| matches!(protocol, Protocol::Udp(_)));
    let is_tcp = addr
        .iter()
        .any(|protocol| matches!(protocol, Protocol::Tcp(_)));
    #[cfg(feature = "testing")]
    let is_memory = addr
        .iter()
        .any(|protocol| matches!(protocol, Protocol::Memory(_)));
    match mode {
        plugin::TransportMode::Tcp => is_tcp,
        plugin::TransportMode::Quic => is_udp,
        plugin::TransportMode::Both => is_tcp || is_udp,
        #[cfg(feature = "testing")]
        plugin::TransportMode::Memory => is_memory,
    }
}

#[cfg(test)]
mod tests {
    use libp2p::Multiaddr;

    use super::matches_transport;
    use crate::plugin::TransportMode;

    #[test]
    fn test_usage() {
        let tcp: Multiaddr = "/ip4/10.0.0.2/tcp/4001".parse().unwrap();
        let quic: Multiaddr = "/ip4/10.0.0.2/udp/4001/quic-v1".parse().unwrap();
        assert!(matches_transport(TransportMode::Tcp, &tcp));
        assert!(!matches_transport(TransportMode::Tcp, &quic));
        assert!(matches_transport(TransportMode::Quic, &quic));
        assert!(!matches_transport(TransportMode::Quic, &tcp));
        assert!(matches_transport(TransportMode::Both, &tcp));
        assert!(matches_transport(TransportMode::Both, &quic));

        #[cfg(feature = "testing")]
        {
            let memory: Multiaddr = "/memory/7".parse().unwrap();
            assert!(matches_transport(TransportMode::Memory, &memory));
            assert!(!matches_transport(TransportMode::Memory, &tcp));
            assert!(!matches_transport(TransportMode::Memory, &quic));
            assert!(!matches_transport(TransportMode::Tcp, &memory));
            assert!(!matches_transport(TransportMode::Quic, &memory));
            assert!(!matches_transport(TransportMode::Both, &memory));
        }
    }
}

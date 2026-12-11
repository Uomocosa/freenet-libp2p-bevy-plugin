use libp2p::Multiaddr;
use libp2p::multiaddr::Protocol;
use vocabulary::ConnectionKind;

pub trait ConnectionKindOf {
    fn connection_kind_of(&self) -> ConnectionKind;
}

impl ConnectionKindOf for Multiaddr {
    fn connection_kind_of(&self) -> ConnectionKind {
        if self
            .iter()
            .any(|protocol| matches!(protocol, Protocol::P2pCircuit))
        {
            return ConnectionKind::Relayed;
        }
        if self
            .iter()
            .any(|protocol| matches!(protocol, Protocol::QuicV1 | Protocol::Quic))
        {
            return ConnectionKind::Quic;
        }
        ConnectionKind::Tcp
    }
}

#[cfg(test)]
mod tests {
    use super::ConnectionKindOf;
    use libp2p::Multiaddr;
    use vocabulary::ConnectionKind;

    #[test]
    fn test_usage() {
        let tcp: Multiaddr = "/ip4/10.0.0.2/tcp/4001".parse().expect("tcp");
        assert_eq!(tcp.connection_kind_of(), ConnectionKind::Tcp);
        let quic: Multiaddr = "/ip4/10.0.0.2/udp/4001/quic-v1".parse().expect("quic");
        assert_eq!(quic.connection_kind_of(), ConnectionKind::Quic);
        let relay_peer = libp2p::PeerId::random().to_string();
        let relayed: Multiaddr = format!("/ip4/10.0.0.2/tcp/4001/p2p/{relay_peer}/p2p-circuit")
            .parse()
            .expect("relayed");
        assert_eq!(relayed.connection_kind_of(), ConnectionKind::Relayed);
    }
}

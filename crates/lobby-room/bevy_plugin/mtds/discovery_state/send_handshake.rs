use crate::discovery;
use crate::p2p;
use discovery::state_machine::{DiscoveryState, Output};
use vocabulary;

#[must_use]
pub fn send_handshake(state: &DiscoveryState, peer: &vocabulary::PeerId) -> Vec<Output> {
    let data = bincode::serialize(&state.handshake()).unwrap_or_default();
    vec![Output::NetCommand(p2p::NetCommand::PeerExchange {
        peer_id: peer.clone(),
        data,
    })]
}

#[cfg(test)]
mod tests {
    use super::send_handshake;
    use crate::discovery;
    use crate::p2p;
    use discovery::state_machine::{DiscoveryState, Output};
    use vocabulary;

    #[test]
    fn test_usage() {
        let state = DiscoveryState::new(vocabulary::Peer {
            id: vocabulary::PeerId::from("me"),
            addrs: vec![vocabulary::PeerAddr::from("/ip4/9")],
        });
        let outputs = send_handshake(&state, &vocabulary::PeerId::from("a"));
        assert!(matches!(
            outputs.as_slice(),
            [Output::NetCommand(p2p::NetCommand::PeerExchange { peer_id, .. })] if peer_id.as_str() == "a"
        ));
    }
}

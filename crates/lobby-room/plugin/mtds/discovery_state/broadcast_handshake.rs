use crate::discovery;
use discovery::state_machine::{DiscoveryState, Output};
use vocabulary;

#[must_use]
pub fn broadcast_handshake(state: &DiscoveryState) -> Vec<Output> {
    let peers: Vec<vocabulary::PeerId> = state.connected.iter().cloned().collect();
    peers
        .iter()
        .flat_map(|peer| state.send_handshake(peer))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::broadcast_handshake;
    use crate::discovery;
    use discovery::state_machine::DiscoveryState;
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut state = DiscoveryState::new(vocabulary::Peer {
            id: vocabulary::PeerId::from("me"),
            addrs: vec![vocabulary::PeerAddr::from("/ip4/9")],
        });
        state.connected.insert(vocabulary::PeerId::from("a"));
        state.connected.insert(vocabulary::PeerId::from("b"));
        assert_eq!(broadcast_handshake(&state).len(), 2);
    }
}

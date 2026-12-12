use crate::direct_dial;
use vocabulary;

pub fn is_friend(state: &direct_dial::state_machine::DialState, id: &vocabulary::PeerId) -> bool {
    state
        .entries
        .iter()
        .any(|entry| entry.peer.id == *id && entry.kind == direct_dial::KnownPeerKind::Friend)
}

#[cfg(test)]
mod tests {
    use super::is_friend;
    use crate::direct_dial;
    use vocabulary;

    #[test]
    fn test_usage() {
        let alice = vocabulary::PeerId::from("alice");
        let mut book = direct_dial::PeerBook::default();
        book.push(direct_dial::KnownPeer {
            peer: vocabulary::Peer {
                id: alice.clone(),
                addrs: Vec::new(),
            },
            kind: direct_dial::KnownPeerKind::Friend,
        });
        let state = direct_dial::state_machine::DialState::from_peer_book(
            &book,
            vocabulary::UnixTime::EPOCH,
        );
        assert!(is_friend(&state, &alice));
        assert!(!is_friend(&state, &vocabulary::PeerId::from("mallory")));
    }
}

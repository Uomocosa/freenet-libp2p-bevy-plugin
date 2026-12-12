use crate::direct_dial;
use vocabulary;

#[must_use]
pub fn from_peer_book(
    book: &direct_dial::PeerBook,
    now: vocabulary::UnixTime,
) -> direct_dial::state_machine::DialState {
    let mut state = direct_dial::state_machine::DialState::default();
    for entry in book.iter() {
        state
            .entries
            .push(direct_dial::state_machine::DialKnownPeer {
                peer: entry.peer.clone(),
                kind: entry.kind,
                failed_attempts: 0,
                next_attempt: vocabulary::Deadline::at(now),
            });
    }
    state
}
#[cfg(test)]
mod tests {
    use super::from_peer_book;
    use crate::direct_dial;
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut book = direct_dial::PeerBook::default();
        assert!(book.add_friend(vocabulary::Peer {
            id: vocabulary::PeerId::from("alice"),
            addrs: vec![vocabulary::PeerAddr::from("/ip4/127.0.0.1/tcp/4001")],
        }));
        let state = from_peer_book(&book, vocabulary::UnixTime::from_secs(7));
        assert_eq!(state.entries.len(), 1);
        assert_eq!(
            state.entries[0].next_attempt,
            vocabulary::Deadline::at(vocabulary::UnixTime::from_secs(7))
        );
    }
}

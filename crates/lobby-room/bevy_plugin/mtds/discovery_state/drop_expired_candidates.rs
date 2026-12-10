use crate::discovery;
use crate::time;
use discovery::state_machine::DiscoveryState;

pub fn drop_expired_candidates(state: &mut DiscoveryState, now: time::UnixTime) {
    let ttl = state.lease_limits.lease_ttl;
    state
        .candidates
        .retain(|_, candidate| now.elapsed_since(candidate.seen_at) <= ttl);
}
#[cfg(test)]
mod tests {
    use super::drop_expired_candidates;
    use crate::discovery;
    use crate::time;
    use discovery::state_machine::DiscoveryState;
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut state = DiscoveryState::new(vocabulary::Peer {
            id: vocabulary::PeerId::from("me"),
            addrs: Vec::new(),
        });
        for (peer, seen_at) in [("fresh", 90), ("stale", 0)] {
            state.candidates.insert(
                vocabulary::PeerId::from(peer),
                discovery::state_machine::Candidate {
                    addrs: vec![vocabulary::PeerAddr::from("/ip4/1")],
                    seen_at: time::UnixTime::from_secs(seen_at),
                },
            );
        }
        drop_expired_candidates(&mut state, time::UnixTime::from_secs(100));
        let left: Vec<_> = state.candidates.keys().cloned().collect();
        assert_eq!(left, vec![vocabulary::PeerId::from("fresh")]);
    }
}

use crate::discovery;
use discovery::state_machine::{DiscoveryState, Output};
use vocabulary;

#[must_use]
pub fn dial_candidates(state: &mut DiscoveryState, now: vocabulary::UnixTime) -> Vec<Output> {
    if state.room.is_none() {
        return Vec::new();
    }
    let redial_interval = discovery::state_machine::REDIAL_INTERVAL;
    let due: Vec<vocabulary::Peer> = state
        .candidates
        .iter()
        .filter(|(peer, _)| !state.connected.contains(*peer))
        .filter(|(peer, _)| {
            state
                .redial_after
                .get(*peer)
                .is_none_or(|redial| redial.is_due(now))
        })
        .map(|(peer, candidate)| vocabulary::Peer {
            id: peer.clone(),
            addrs: candidate.addrs.clone(),
        })
        .collect();
    tracing::debug!(
        target: "discovery",
        candidates = state.candidates.len(),
        due = due.len(),
        "discovery dial candidates evaluated"
    );
    let mut outputs = Vec::new();
    for peer in due {
        tracing::debug!(target: "discovery", peer = %peer.id.as_str(), "discovery dial candidate");
        state.redial_after.insert(
            peer.id.clone(),
            vocabulary::Deadline::from_now_plus(now, redial_interval),
        );
        outputs.push(Output::NetCommand(vocabulary::NetCommand::Dial(peer)));
    }
    outputs
}
#[cfg(test)]
mod tests {
    use super::dial_candidates;
    use crate::discovery;
    use discovery::state_machine::{DiscoveryState, Output};
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut state = DiscoveryState::new(vocabulary::Peer {
            id: vocabulary::PeerId::from("me"),
            addrs: Vec::new(),
        });
        state.room = Some(discovery::JoinedRoom {
            name: discovery::RoomName::from("r"),
            created_at: vocabulary::UnixTime::EPOCH,
            phase: discovery::JoinPhase::Ready,
            members: discovery::Members::new(),
            how_entered: discovery::HowRoomWasEntered::Created,
        });
        let peers = vec![
            vocabulary::Peer {
                id: vocabulary::PeerId::from("a"),
                addrs: vec![vocabulary::PeerAddr::from("/ip4/1")],
            },
            vocabulary::Peer {
                id: vocabulary::PeerId::from("b"),
                addrs: vec![vocabulary::PeerAddr::from("/ip4/2")],
            },
        ];
        state.add_candidates(peers, vocabulary::UnixTime::from_secs(1));
        state.connected.insert(vocabulary::PeerId::from("b"));
        let mut outputs = dial_candidates(&mut state, vocabulary::UnixTime::from_secs(10));
        outputs.extend(dial_candidates(
            &mut state,
            vocabulary::UnixTime::from_secs(10),
        ));
        assert!(matches!(
            outputs.as_slice(),
            [Output::NetCommand(vocabulary::NetCommand::Dial(peer))] if peer.id.as_str() == "a"
        ));
        assert_eq!(
            dial_candidates(&mut state, vocabulary::UnixTime::from_secs(12)).len(),
            1
        );
    }
}

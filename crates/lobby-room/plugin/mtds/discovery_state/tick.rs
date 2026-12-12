use crate::discovery;
use discovery::state_machine::{DiscoveryState, Output};
use vocabulary;

#[must_use]
pub fn tick(state: &mut DiscoveryState, now: vocabulary::UnixTime) -> Vec<Output> {
    let mut outputs = state.dial_candidates(now);
    if state.next_handshake.is_due(now) && state.room.is_some() {
        outputs.extend(state.broadcast_handshake());
        state.next_handshake =
            vocabulary::Deadline::from_now_plus(now, discovery::state_machine::HANDSHAKE_EVERY);
    }
    state.drop_expired_candidates(now);
    outputs.extend(state.drop_members_past_grace(now));
    outputs.extend(state.drop_lobby_members_whose_lease_lapsed(now));
    outputs.extend(state.wait_for_contract_self_heal(now));
    outputs.push(Output::NetCommand(
        vocabulary::NetCommand::MeasureHistoryStore,
    ));
    outputs
}
#[cfg(test)]
mod tests {
    use super::tick;
    use crate::discovery;
    use discovery::state_machine::DiscoveryState;
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut state = DiscoveryState::new(vocabulary::Peer {
            id: vocabulary::PeerId::from("me"),
            addrs: Vec::new(),
        });
        state.connected.insert(vocabulary::PeerId::from("a"));
        state.room = Some(discovery::JoinedRoom {
            name: discovery::RoomName::from("r"),
            created_at: vocabulary::UnixTime::EPOCH,
            phase: discovery::JoinPhase::Ready,
            members: discovery::Members::new(),
            how_entered: discovery::HowRoomWasEntered::Created,
        });
        let mut outputs = tick(&mut state, vocabulary::UnixTime::from_secs(100));
        outputs.extend(tick(&mut state, vocabulary::UnixTime::from_secs(101)));
        assert_eq!(
            state.next_handshake,
            vocabulary::Deadline::from_now_plus(
                vocabulary::UnixTime::from_secs(100),
                discovery::state_machine::HANDSHAKE_EVERY
            )
        );
        let measures = outputs
            .iter()
            .filter(|output| {
                **output
                    == discovery::state_machine::Output::NetCommand(
                        vocabulary::NetCommand::MeasureHistoryStore,
                    )
            })
            .count();
        assert_eq!((outputs.len(), measures), (3, 2));
    }
}

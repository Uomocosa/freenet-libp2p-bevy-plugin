use crate::discovery;
use discovery::state_machine::{DiscoveryState, Output};
use vocabulary;

pub fn leave(state: &mut DiscoveryState, now: vocabulary::UnixTime) -> Vec<Output> {
    let Some(room) = state.room.take() else {
        return Vec::new();
    };
    state.held_rooms.insert(
        room.name.clone(),
        discovery::state_machine::HeldRoomHistory {
            created_at: room.created_at,
            left_at: now,
        },
    );
    state.candidates.clear();
    state.redial_after.clear();
    let mut outputs = state.broadcast_handshake();
    outputs.push(Output::Notify(discovery::Event::Left(room.name)));
    outputs
}
#[cfg(test)]
mod tests {
    use super::leave;
    use crate::discovery;
    use discovery::state_machine::DiscoveryState;
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut state = DiscoveryState::new(vocabulary::Peer {
            id: vocabulary::PeerId::from("me"),
            addrs: Vec::new(),
        });
        assert_eq!(
            leave(&mut state, vocabulary::UnixTime::from_secs(1)),
            Vec::new()
        );
        state.room = Some(discovery::JoinedRoom {
            name: discovery::RoomName::from("r"),
            created_at: vocabulary::UnixTime::EPOCH,
            phase: discovery::JoinPhase::Ready,
            members: discovery::Members::new(),
            how_entered: discovery::HowRoomWasEntered::Created,
        });
        let outputs = leave(&mut state, vocabulary::UnixTime::from_secs(2));
        assert!(state.room.is_none());
        assert_eq!(outputs.len(), 1);
        assert!(matches!(
            outputs.as_slice(),
            [discovery::state_machine::Output::Notify(
                discovery::Event::Left(_)
            )]
        ));
    }
}

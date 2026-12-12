use crate::discovery;
use discovery::state_machine::{DiscoveryState, HeartbeatTarget};

#[must_use]
pub fn heartbeat_targets(state: &DiscoveryState) -> Vec<HeartbeatTarget> {
    let occupants = state.room.iter().map(|room| {
        (
            room.name.clone(),
            room.created_at,
            discovery::RoomMembership::Occupant,
        )
    });
    let history_holders = state.held_rooms.iter().map(|(name, held)| {
        (
            name.clone(),
            held.created_at,
            discovery::RoomMembership::HistoryHolder,
        )
    });
    let departed = state.evicted_rooms.iter().map(|(name, created_at)| {
        (
            name.clone(),
            *created_at,
            discovery::RoomMembership::Departed,
        )
    });
    occupants
        .chain(history_holders)
        .chain(departed)
        .map(|(room, created_at, membership)| HeartbeatTarget {
            room,
            created_at,
            addrs: state.me.addrs.clone(),
            display_name: state.display_name.clone(),
            membership: if state.is_quitting {
                discovery::RoomMembership::Departed
            } else {
                membership
            },
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::heartbeat_targets;
    use crate::discovery;
    use discovery::state_machine::DiscoveryState;
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut state = DiscoveryState::new(vocabulary::Peer {
            id: vocabulary::PeerId::from("me"),
            addrs: vec![vocabulary::PeerAddr::from("/ip4/9")],
        });
        assert_eq!(heartbeat_targets(&state), Vec::new());
        state.room = Some(discovery::JoinedRoom {
            name: discovery::RoomName::from("r"),
            created_at: vocabulary::UnixTime::EPOCH,
            phase: discovery::JoinPhase::Ready,
            members: discovery::Members::new(),
            how_entered: discovery::HowRoomWasEntered::Created,
        });
        state.held_rooms.insert(
            discovery::RoomName::from("old"),
            discovery::state_machine::HeldRoomHistory {
                created_at: vocabulary::UnixTime::EPOCH,
                left_at: vocabulary::UnixTime::from_secs(5),
            },
        );
        state.evicted_rooms.insert(
            discovery::RoomName::from("gone"),
            vocabulary::UnixTime::EPOCH,
        );
        let presences: Vec<_> = heartbeat_targets(&state)
            .into_iter()
            .map(|target| (target.room, target.membership))
            .collect();
        assert_eq!(
            presences,
            vec![
                (
                    discovery::RoomName::from("r"),
                    discovery::RoomMembership::Occupant
                ),
                (
                    discovery::RoomName::from("old"),
                    discovery::RoomMembership::HistoryHolder
                ),
                (
                    discovery::RoomName::from("gone"),
                    discovery::RoomMembership::Departed
                ),
            ]
        );
        state.is_quitting = true;
        assert!(
            heartbeat_targets(&state)
                .iter()
                .all(|target| target.membership == discovery::RoomMembership::Departed)
        );
    }
}

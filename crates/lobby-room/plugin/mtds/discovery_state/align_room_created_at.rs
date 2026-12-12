use crate::discovery;
use discovery::state_machine::DiscoveryState;

pub fn align_room_created_at(state: &mut DiscoveryState) {
    let Some(room) = state.room.as_ref() else {
        return;
    };
    let Some(record) = state.lobby.get(&room.name) else {
        return;
    };
    let lobby_created_at = record.created_at;
    if let Some(room) = state.room.as_mut() {
        room.created_at = lobby_created_at;
    }
}
#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::align_room_created_at;
    use crate::discovery;
    use discovery::state_machine::DiscoveryState;
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut state = DiscoveryState::new(vocabulary::Peer {
            id: vocabulary::PeerId::from("me"),
            addrs: Vec::new(),
        });
        let room = discovery::RoomName::from("r");
        state.room = Some(discovery::JoinedRoom {
            name: room.clone(),
            created_at: vocabulary::UnixTime::from_secs(500),
            phase: discovery::JoinPhase::Joining {
                since: vocabulary::UnixTime::EPOCH,
            },
            members: discovery::Members::new(),
            how_entered: discovery::HowRoomWasEntered::Created,
        });
        state.lobby.insert(
            room,
            discovery::Room {
                room_size: discovery::RoomSize::DEFAULT,
                created_at: vocabulary::UnixTime::from_secs(100),
                members: BTreeMap::new(),
            },
        );
        align_room_created_at(&mut state);
        assert_eq!(
            state.room.as_ref().map(|room| room.created_at),
            Some(vocabulary::UnixTime::from_secs(100))
        );
    }

    #[test]
    fn leaves_room_untouched_without_a_record() {
        let mut state = DiscoveryState::new(vocabulary::Peer {
            id: vocabulary::PeerId::from("me"),
            addrs: Vec::new(),
        });
        state.room = Some(discovery::JoinedRoom {
            name: discovery::RoomName::from("r"),
            created_at: vocabulary::UnixTime::from_secs(500),
            phase: discovery::JoinPhase::Joining {
                since: vocabulary::UnixTime::EPOCH,
            },
            members: discovery::Members::new(),
            how_entered: discovery::HowRoomWasEntered::Created,
        });
        align_room_created_at(&mut state);
        assert_eq!(
            state.room.as_ref().map(|room| room.created_at),
            Some(vocabulary::UnixTime::from_secs(500))
        );
    }
}

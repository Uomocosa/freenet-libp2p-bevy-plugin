use discovery::state_machine::DiscoveryState;
use lobby_room_plugin::discovery;

#[must_use]
pub fn is_in_room(state: &DiscoveryState) -> bool {
    state
        .room
        .as_ref()
        .is_some_and(|room| room.phase == discovery::JoinPhase::Ready)
}

#[cfg(test)]
mod tests {
    use discovery::state_machine::DiscoveryState;

    use lobby_room_plugin::discovery;
    use lobby_room_plugin::vocabulary;

    use super::is_in_room;

    fn status_with(phase: discovery::JoinPhase) -> DiscoveryState {
        lobby_room_plugin::testing::DiscoveryStateBuilder::new(vocabulary::PeerId::from("me"))
            .in_room(discovery::JoinedRoom {
                name: discovery::RoomName::from("alpha"),
                created_at: lobby_room_plugin::vocabulary::UnixTime::EPOCH,
                phase,
                members: discovery::Members::new(),
                how_entered: discovery::HowRoomWasEntered::Created,
            })
            .build()
    }

    fn empty_state() -> DiscoveryState {
        lobby_room_plugin::testing::DiscoveryStateBuilder::new(vocabulary::PeerId::from("me"))
            .build()
    }

    #[test]
    fn test_usage() {
        assert!(!is_in_room(&empty_state()));
        assert!(!is_in_room(&status_with(discovery::JoinPhase::Joining {
            since: lobby_room_plugin::vocabulary::UnixTime::EPOCH
        })));
        assert!(is_in_room(&status_with(discovery::JoinPhase::Ready)));
    }
}

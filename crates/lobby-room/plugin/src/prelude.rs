pub use leyline_freenet::prelude::*;
pub use leyline_libp2p::prelude::*;

pub use crate::discovery::Plugin;
pub use crate::peek::RoomPeekPlugin;
pub use crate::{
    LobbyRoomPlugins,
    discovery::{
        FreenetPort, HolderHeartbeatIntervals, HowRoomWasEntered, JoinPhase, JoinedRoom, Lobby,
        Members, Room, RoomFriend, RoomMember, RoomMembership, RoomName, RoomRoster, RoomSize,
    },
};

#[cfg(feature = "ui")]
pub use crate::ui::direct_dial::FriendsUiPlugin;
#[cfg(feature = "ui")]
pub use crate::ui::discovery::{LobbyRoomUiPlugin, PreviewFriendsCardPlugin};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage() {
        let room_name = RoomName::from("room");
        let room_size = RoomSize::DEFAULT;
        assert_eq!(room_name.as_str(), "room");
        assert_eq!(room_size.get(), 8);
    }
}

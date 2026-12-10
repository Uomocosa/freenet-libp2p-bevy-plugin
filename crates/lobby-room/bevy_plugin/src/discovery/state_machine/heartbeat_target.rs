use atomic_delegate_macros::atomic_delegates;
use serde::{Deserialize, Serialize};

use crate::discovery;
use crate::time;
use vocabulary;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeartbeatTarget {
    pub room: discovery::RoomName,
    pub created_at: time::UnixTime,
    pub addrs: Vec<vocabulary::PeerAddr>,
    pub display_name: vocabulary::Username,
    pub membership: discovery::RoomMembership,
}

#[atomic_delegates]
impl HeartbeatTarget {
    #[must_use]
    pub fn build_lobby_delta(
        &self,
        me: &vocabulary::PeerId,
        room_size: discovery::RoomSize,
        now: time::UnixTime,
    ) -> discovery::Lobby {
    }
}

// no test_usage necessary

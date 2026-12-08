use atomic_delegate_macros::atomic_delegates;
use serde::{Deserialize, Serialize};

use crate::discovery;
use crate::identity;
use crate::time;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeartbeatTarget {
    pub room: discovery::RoomName,
    pub created_at: time::UnixTime,
    pub addrs: Vec<identity::PeerAddr>,
    pub display_name: identity::Username,
    pub membership: discovery::RoomMembership,
}

#[atomic_delegates]
impl HeartbeatTarget {
    #[must_use]
    pub fn build_lobby_delta(
        &self,
        me: &identity::PeerId,
        room_size: discovery::RoomSize,
        now: time::UnixTime,
    ) -> discovery::Lobby {
    }
}

// no test_usage necessary

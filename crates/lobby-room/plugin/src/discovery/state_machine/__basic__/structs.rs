use serde::{Deserialize, Serialize};

use crate::discovery;
use vocabulary;

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Handshake {
    pub room: Option<discovery::RoomName>,
    pub addrs: Vec<vocabulary::PeerAddr>,
    pub peers: Vec<vocabulary::Peer>,
    pub display_name: vocabulary::Username,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeldRoomHistory {
    pub created_at: vocabulary::UnixTime,
    pub left_at: vocabulary::UnixTime,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObservedLobbyHeartbeat {
    pub remote_updated_at: vocabulary::UnixTime,
    pub first_seen_locally_at: vocabulary::UnixTime,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub addrs: Vec<vocabulary::PeerAddr>,
    pub seen_at: vocabulary::UnixTime,
}

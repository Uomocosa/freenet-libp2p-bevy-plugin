use serde::{Deserialize, Serialize};

use crate::discovery;
use crate::time;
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
    pub created_at: time::UnixTime,
    pub left_at: time::UnixTime,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObservedLobbyHeartbeat {
    pub remote_updated_at: time::UnixTime,
    pub first_seen_locally_at: time::UnixTime,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub addrs: Vec<vocabulary::PeerAddr>,
    pub seen_at: time::UnixTime,
}

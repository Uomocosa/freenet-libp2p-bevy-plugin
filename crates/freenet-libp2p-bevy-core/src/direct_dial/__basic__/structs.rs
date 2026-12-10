use serde::{Deserialize, Serialize};

use crate::direct_dial;
use vocabulary;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnownPeer {
    pub peer: vocabulary::Peer,
    pub kind: direct_dial::KnownPeerKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FriendView {
    pub id: vocabulary::PeerId,
    pub name: String,
    pub presence: direct_dial::FriendPresence,
}

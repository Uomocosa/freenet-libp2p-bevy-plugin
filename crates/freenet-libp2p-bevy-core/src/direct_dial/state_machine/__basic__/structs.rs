use serde::{Deserialize, Serialize};

use crate::direct_dial;
use crate::time;
use vocabulary;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DialKnownPeer {
    pub peer: vocabulary::Peer,
    pub kind: direct_dial::KnownPeerKind,
    pub failed_attempts: u32,
    pub next_attempt: time::Deadline,
}

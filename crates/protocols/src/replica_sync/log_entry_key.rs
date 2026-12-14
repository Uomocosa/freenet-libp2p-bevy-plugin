use serde::{Deserialize, Serialize};

use vocabulary;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct LogEntryKey {
    pub lamport: u32,
    pub author: vocabulary::PeerId,
    pub seq: u64,
}

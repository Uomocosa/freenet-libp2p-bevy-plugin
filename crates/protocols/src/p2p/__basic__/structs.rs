use serde::{Deserialize, Serialize};
use vocabulary;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryManifest {
    pub lamport_max: u64,
    pub chunk_count: u32,
    pub content_hash: vocabulary::ContentHash,
}

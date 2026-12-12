use atomic_delegate_macros::atomic_delegates;
use serde::{Deserialize, Serialize};

use crate::HistoryChunkId;
use crate::HistoryKeyPrefix;
use crate::HistoryRecordKey;

/// Kind of a DHT record used to store zone history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ZoneHistoryRecordKind {
    Manifest(HistoryKeyPrefix),
    Chunk(HistoryChunkId),
}

#[atomic_delegates]
impl ZoneHistoryRecordKind {
    pub fn parse_history_record_key(record_key: &[u8]) -> Option<Self> {}
}

impl ZoneHistoryRecordKind {
    #[must_use]
    pub fn history_record_key(&self) -> HistoryRecordKey {
        match self {
            Self::Manifest(prefix) => {
                HistoryRecordKey::from(format!("zone/history/{}/manifest", prefix.as_str()))
            }
            Self::Chunk(chunk) => HistoryRecordKey::from(format!(
                "zone/history/{}/{}/chunk/{:08}",
                chunk.prefix.as_str(),
                chunk.content_hash.as_str(),
                *chunk.chunk
            )),
        }
    }
    #[must_use]
    pub const fn record_prefix(&self) -> &HistoryKeyPrefix {
        match self {
            Self::Manifest(prefix) => prefix,
            Self::Chunk(chunk_id) => &chunk_id.prefix,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ZoneHistoryRecordKind;
    use crate::HistoryKeyPrefix;

    #[test]
    fn test_usage() {
        let manifest = ZoneHistoryRecordKind::Manifest(HistoryKeyPrefix::from("abc"));
        assert!(
            ZoneHistoryRecordKind::history_record_key(&manifest)
                .as_ref()
                .starts_with(b"zone/")
        );
    }
}

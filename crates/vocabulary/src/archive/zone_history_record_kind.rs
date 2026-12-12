use atomic_delegate_macros::atomic_delegates;
use derive_more::{Deref, Display, From};
use serde::{Deserialize, Serialize};

use crate::HistoryChunkId;
use crate::HistoryKeyPrefix;

/// Kind of a DHT record used to store zone history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ZoneHistoryRecordKind {
    Manifest(HistoryKeyPrefix),
    Chunk(HistoryChunkId),
}

/// DHT record key for a zone history entry.
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, Deref, Display, From,
)]
#[from(forward)]
pub struct HistoryRecordKey(pub String);

#[rustfmt::skip]
impl AsRef<[u8]> for HistoryRecordKey {
    fn as_ref(&self) -> &[u8] { self.as_bytes() }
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
    use super::{HistoryRecordKey, ZoneHistoryRecordKind};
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

    #[test]
    fn history_record_key_reads_as_text_and_bytes() {
        let key = HistoryRecordKey::from("zone/history/abc/manifest");
        assert_eq!(key.as_str(), "zone/history/abc/manifest");
        assert_eq!(key.as_ref(), b"zone/history/abc/manifest");
    }
}

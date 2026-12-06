use serde::{Deserialize, Serialize};

use crate::ChunkIndex;
use crate::ContentHash;
use crate::HistoryKeyPrefix;

/// Identifier for one chunk of a zone history snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryChunkId {
    pub prefix: HistoryKeyPrefix,
    pub content_hash: ContentHash,
    pub chunk: ChunkIndex,
}

#[cfg(test)]
mod tests {
    use super::HistoryChunkId;
    use crate::ChunkIndex;
    use crate::ContentHash;
    use crate::HistoryKeyPrefix;

    #[test]
    fn test_usage() {
        let id = HistoryChunkId {
            prefix: HistoryKeyPrefix::from("prefix"),
            content_hash: ContentHash::from("hash"),
            chunk: ChunkIndex::from(1_u64),
        };
        assert_eq!(id.prefix.as_str(), "prefix");
        assert_eq!(id.content_hash.as_str(), "hash");
        assert_eq!(*id.chunk, 1_u64);
    }
}

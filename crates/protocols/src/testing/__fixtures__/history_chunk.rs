use vocabulary;

#[must_use]
pub fn history_chunk(
    prefix: &str,
    content_hash: &str,
    chunk: u64,
) -> vocabulary::ZoneHistoryRecordKind {
    vocabulary::ZoneHistoryRecordKind::Chunk(vocabulary::HistoryChunkId {
        prefix: vocabulary::HistoryKeyPrefix::from(prefix),
        content_hash: vocabulary::ContentHash::from(content_hash),
        chunk: vocabulary::ChunkIndex(chunk),
    })
}

#[cfg(test)]
mod tests {

    use super::history_chunk;
    use vocabulary;

    #[test]
    fn test_usage() {
        let kind = history_chunk("abc", "def", 7);
        let vocabulary::ZoneHistoryRecordKind::Chunk(id) = kind else {
            panic!("expected a chunk record");
        };
        assert_eq!(id.prefix, vocabulary::HistoryKeyPrefix::from("abc"));
        assert_eq!(id.content_hash, vocabulary::ContentHash::from("def"));
        assert_eq!(id.chunk, vocabulary::ChunkIndex(7));
    }
}

use crate::ChunkIndex;
use crate::ContentHash;
use crate::HistoryChunkId;
use crate::HistoryKeyPrefix;
use crate::ZoneHistoryRecordKind;

#[must_use]
pub fn parse_history_record_key(record_key: &[u8]) -> Option<ZoneHistoryRecordKind> {
    let raw = std::str::from_utf8(record_key).ok()?;
    let rest = raw.strip_prefix("zone/history/")?;
    let (prefix, rest) = rest.split_once('/')?;
    if rest == "manifest" {
        return Some(ZoneHistoryRecordKind::Manifest(HistoryKeyPrefix::from(
            prefix,
        )));
    }
    let (content_hash, rest) = rest.split_once('/')?;
    let (kind, chunk) = rest.split_once('/')?;
    if kind != "chunk" {
        return None;
    }
    Some(ZoneHistoryRecordKind::Chunk(HistoryChunkId {
        prefix: HistoryKeyPrefix::from(prefix),
        content_hash: ContentHash::from(content_hash),
        chunk: ChunkIndex(chunk.parse().ok()?),
    }))
}

#[cfg(test)]
mod tests {
    use super::parse_history_record_key;
    use crate::ChunkIndex;
    use crate::ContentHash;
    use crate::HistoryChunkId;
    use crate::HistoryKeyPrefix;
    use crate::ZoneHistoryRecordKind;

    #[test]
    fn test_usage() {
        let key = ZoneHistoryRecordKind::Chunk(HistoryChunkId {
            prefix: HistoryKeyPrefix::from("abc"),
            content_hash: ContentHash::from("def"),
            chunk: ChunkIndex(7),
        })
        .history_record_key();
        assert_eq!(
            parse_history_record_key(key.as_ref()),
            Some(ZoneHistoryRecordKind::Chunk(HistoryChunkId {
                prefix: HistoryKeyPrefix::from("abc"),
                content_hash: ContentHash::from("def"),
                chunk: ChunkIndex(7),
            }))
        );
    }

    #[test]
    fn test_usage_round_trips_the_manifest() {
        let manifest = ZoneHistoryRecordKind::Manifest(HistoryKeyPrefix::from("abc"));
        let key = manifest.history_record_key();
        assert_eq!(parse_history_record_key(key.as_ref()), Some(manifest));
    }

    #[test]
    fn test_usage_keys_differ_by_content_hash() {
        let first = ZoneHistoryRecordKind::Chunk(HistoryChunkId {
            prefix: HistoryKeyPrefix::from("abc"),
            content_hash: ContentHash::from("aaa"),
            chunk: ChunkIndex(0),
        })
        .history_record_key();
        let second = ZoneHistoryRecordKind::Chunk(HistoryChunkId {
            prefix: HistoryKeyPrefix::from("abc"),
            content_hash: ContentHash::from("bbb"),
            chunk: ChunkIndex(0),
        })
        .history_record_key();
        assert_ne!(first.as_ref(), second.as_ref());
    }

    #[test]
    fn test_usage_rejects_non_history_keys() {
        assert_eq!(parse_history_record_key(b"zone/zone/zone-a"), None);
        assert_eq!(parse_history_record_key(b"zone/history/zone-a/xx"), None);
        assert_eq!(
            parse_history_record_key(b"zone/history/abc/def/other/1"),
            None
        );
        assert_eq!(parse_history_record_key(b"a/b/c/d"), None);
    }
}

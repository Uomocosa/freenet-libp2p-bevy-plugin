use crate::swarm;
use std::collections::BTreeMap;

pub fn measure_history_store<Payload: vocabulary::GamePayload>(
    state: &mut swarm::LoopState<Payload>,
) -> BTreeMap<vocabulary::HistoryKeyPrefix, vocabulary::HistoryByteCount> {
    use libp2p::kad::store::RecordStore;
    use vocabulary;
    state
        .swarm
        .behaviour_mut()
        .kademlia
        .store_mut()
        .records()
        .filter_map(|record| {
            let prefix = match vocabulary::ZoneHistoryRecordKind::parse_history_record_key(
                record.key.as_ref(),
            )? {
                vocabulary::ZoneHistoryRecordKind::Manifest(prefix) => prefix,
                vocabulary::ZoneHistoryRecordKind::Chunk(chunk) => chunk.prefix,
            };
            Some((
                prefix,
                u64::try_from(record.value.len()).unwrap_or(u64::MAX),
            ))
        })
        .fold(BTreeMap::new(), |mut totals, (prefix, bytes)| {
            let total: &mut vocabulary::HistoryByteCount = totals.entry(prefix).or_default();
            *total = vocabulary::HistoryByteCount::from(total.saturating_add(bytes));
            totals
        })
}

#[cfg(test)]
mod tests {
    use super::measure_history_store;

    use crate::testing;
    use vocabulary;

    #[tokio::test]
    async fn test_usage() {
        let (mut state, _rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let prefix = vocabulary::HistoryKeyPrefix::from("abc");
        let chunk = vocabulary::ZoneHistoryRecordKind::Chunk(vocabulary::HistoryChunkId {
            prefix: prefix.clone(),
            content_hash: vocabulary::ContentHash::from("h"),
            chunk: vocabulary::ChunkIndex(0),
        });
        state.put_history_record(
            &vocabulary::ZoneHistoryRecordKind::Manifest(prefix.clone()),
            vec![1, 2, 3],
            std::time::Duration::from_secs(90),
        );
        state.put_history_record(&chunk, vec![0; 10], std::time::Duration::from_secs(90));
        let measured = measure_history_store(&mut state);
        assert_eq!(
            measured.get(&prefix),
            Some(&vocabulary::HistoryByteCount(13))
        );
    }
}

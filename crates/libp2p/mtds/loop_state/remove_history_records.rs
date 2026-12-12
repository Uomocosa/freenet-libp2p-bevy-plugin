use crate::swarm;

pub fn remove_history_records<Payload: vocabulary::GamePayload>(
    state: &mut swarm::LoopState<Payload>,
    prefix: &vocabulary::HistoryKeyPrefix,
) {
    use libp2p::kad::store::RecordStore;
    use vocabulary;
    let store = state.swarm.behaviour_mut().kademlia.store_mut();
    let doomed: Vec<_> = store
        .records()
        .filter(|record| {
            matches!(
                vocabulary::ZoneHistoryRecordKind::parse_history_record_key(record.key.as_ref()),
                Some(vocabulary::ZoneHistoryRecordKind::Manifest(ref found)) if found == prefix
            ) || matches!(
                vocabulary::ZoneHistoryRecordKind::parse_history_record_key(record.key.as_ref()),
                Some(vocabulary::ZoneHistoryRecordKind::Chunk(ref chunk)) if chunk.prefix == *prefix
            )
        })
        .map(|record| record.key.clone())
        .collect();
    for key in &doomed {
        store.remove(key);
    }
}

#[cfg(test)]
mod tests {
    use super::remove_history_records;

    use crate::testing;
    use vocabulary;

    #[tokio::test]
    async fn test_usage() {
        let (mut state, _rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let gone = vocabulary::HistoryKeyPrefix::from("gone");
        let kept = vocabulary::HistoryKeyPrefix::from("kept");
        for prefix in [&gone, &kept] {
            state.put_history_record(
                &vocabulary::ZoneHistoryRecordKind::Manifest(prefix.clone()),
                vec![1],
                std::time::Duration::from_secs(90),
            );
        }
        remove_history_records(&mut state, &gone);
        let measured = state.measure_history_store();
        assert!(!measured.contains_key(&gone));
        assert!(measured.contains_key(&kept));
    }
}

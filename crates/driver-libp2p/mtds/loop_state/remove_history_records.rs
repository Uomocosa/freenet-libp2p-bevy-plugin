use crate::swarm;
use freenet_libp2p_bevy_core::p2p;

pub fn remove_history_records<Payload: p2p::traits::Message>(
    state: &mut swarm::LoopState<Payload>,
    prefix: &p2p::HistoryKeyPrefix,
) {
    use libp2p::kad::store::RecordStore;
    let store = state.swarm.behaviour_mut().kademlia.store_mut();
    let doomed: Vec<_> = store
        .records()
        .filter(|record| {
            matches!(
                p2p::ZoneHistoryRecordKind::parse_history_record_key(record.key.as_ref()),
                Some(p2p::ZoneHistoryRecordKind::Manifest(ref found)) if found == prefix
            ) || matches!(
                p2p::ZoneHistoryRecordKind::parse_history_record_key(record.key.as_ref()),
                Some(p2p::ZoneHistoryRecordKind::Chunk(ref chunk)) if chunk.prefix == *prefix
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
    use freenet_libp2p_bevy_core::p2p;

    #[tokio::test]
    async fn test_usage() {
        let (mut state, _rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let gone = p2p::HistoryKeyPrefix::from("gone");
        let kept = p2p::HistoryKeyPrefix::from("kept");
        for prefix in [&gone, &kept] {
            state.put_history_record(
                &p2p::ZoneHistoryRecordKind::Manifest(prefix.clone()),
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

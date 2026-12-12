use crate::swarm;
use libp2p::kad;
use std::time::Duration;
use vocabulary;

pub fn put_history_record<Payload: vocabulary::GamePayload>(
    state: &mut swarm::LoopState<Payload>,
    id: &vocabulary::ZoneHistoryRecordKind,
    value: Vec<u8>,
    ttl: Duration,
) {
    let record = kad::Record {
        key: kad::RecordKey::new(&id.history_record_key()),
        value,
        publisher: None,
        expires: std::time::Instant::now().checked_add(ttl),
    };
    if let Err(error) = state
        .swarm
        .behaviour_mut()
        .kademlia
        .put_record(record, kad::Quorum::One)
    {
        state
            .event_tx
            .send(vocabulary::Incoming::Net(
                vocabulary::NetEvent::HistoryRecordPutFailed {
                    id: id.clone(),
                    reason: format!("{error:?}"),
                },
            ))
            .ok();
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::put_history_record;

    use crate::testing;

    use leyline_protocols::testing as protocols_testing;
    use libp2p::kad;
    use libp2p::kad::store::RecordStore;
    use vocabulary;

    #[tokio::test]
    async fn test_usage() {
        let (mut state, mut rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let id = protocols_testing::manifest("abc");
        put_history_record(&mut state, &id, vec![1, 2, 3], Duration::from_secs(90));
        assert!(
            state
                .swarm
                .behaviour_mut()
                .kademlia
                .store_mut()
                .get(&kad::RecordKey::new(&id.history_record_key()))
                .is_some()
        );
        assert!(rx.try_recv().is_err());
    }

    #[tokio::test]
    async fn test_usage_reports_a_value_the_store_refuses() {
        let (mut state, mut rx) = testing::loop_state::<u32>().expect("swarm loop state");
        put_history_record(
            &mut state,
            &protocols_testing::manifest("abc"),
            vec![0; 70 * 1024],
            Duration::from_secs(90),
        );
        assert!(matches!(
            rx.try_recv(),
            Ok(vocabulary::Incoming::Net(
                vocabulary::NetEvent::HistoryRecordPutFailed { .. }
            ))
        ));
    }
}

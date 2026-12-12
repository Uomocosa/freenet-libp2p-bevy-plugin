use crate::swarm;
use libp2p::kad;

pub fn handle_kademlia_query_result<Payload: vocabulary::GamePayload>(
    state: &swarm::LoopState<Payload>,
    result: kad::QueryResult,
) {
    let Some(event) = swarm::LoopState::<Payload>::history_event(result) else {
        tracing::trace!(target: "p2p", reason = "not a history record", "p2p kademlia result ignored");
        return;
    };
    tracing::debug!(target: "p2p", event = ?event, "p2p kademlia result forwarded");
    if state
        .event_tx
        .send(vocabulary::Incoming::Net(event))
        .is_err()
    {
        tracing::debug!(target: "p2p", dropped = "kademlia result", "p2p event channel closed");
    }
}

#[cfg(test)]
mod tests {
    use libp2p::kad;

    use super::handle_kademlia_query_result;
    use crate::testing;

    use leyline_protocols::testing as protocols_testing;

    #[test]
    fn test_usage() {
        let (state, mut rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let chunk = protocols_testing::history_chunk("abc", "def", 5);
        let forwarded = {
            handle_kademlia_query_result(
                &state,
                testing::kademlia_record_found(chunk.history_record_key()),
            );
            rx.try_recv()
        };
        assert!(matches!(
            forwarded,
            Ok(vocabulary::Incoming::Net(vocabulary::NetEvent::HistoryRecordFound {
                id,
                value,
            })) if id == chunk && value == vec![1, 2, 3]
        ));
    }

    #[test]
    fn test_usage_reports_missing_and_stored_records() {
        let (state, mut rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let chunk = protocols_testing::history_chunk("abc", "def", 5);
        let key = kad::RecordKey::new(&chunk.history_record_key());
        let missing =
            kad::QueryResult::GetRecord(Err(kad::GetRecordError::Timeout { key: key.clone() }));
        let stored = kad::QueryResult::PutRecord(Ok(kad::PutRecordOk { key }));
        assert_eq!(
            testing::net_event_from_kademlia_result(&state, &mut rx, missing),
            Some(vocabulary::NetEvent::HistoryRecordNotFound { id: chunk.clone() })
        );
        assert_eq!(
            testing::net_event_from_kademlia_result(&state, &mut rx, stored),
            Some(vocabulary::NetEvent::HistoryRecordStored { id: chunk })
        );
    }

    #[test]
    fn test_usage_skips_non_history_keys() {
        let (state, mut rx) = testing::loop_state::<u32>().expect("swarm loop state");
        assert_eq!(
            testing::net_event_from_kademlia_result(
                &state,
                &mut rx,
                testing::kademlia_record_found(kad::RecordKey::new(&"zone/zone/zone-a"))
            ),
            None
        );
    }
}

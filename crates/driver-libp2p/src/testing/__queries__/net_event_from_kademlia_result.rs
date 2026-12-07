use libp2p::kad;

use crate::swarm;
use freenet_libp2p_bevy_core::p2p;

#[must_use]
pub fn net_event_from_kademlia_result<Payload: p2p::traits::Message>(
    state: &swarm::LoopState<Payload>,
    rx: &mut tokio::sync::mpsc::UnboundedReceiver<p2p::Event<Payload>>,
    result: kad::QueryResult,
) -> Option<p2p::NetEvent> {
    state.handle_kademlia_query_result(result);
    match rx.try_recv() {
        Ok(p2p::Event::Net(event)) => Some(event),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use libp2p::kad;

    use crate::testing;
    use freenet_libp2p_bevy_core::p2p;
    use freenet_libp2p_bevy_core::testing as core_testing;

    use super::net_event_from_kademlia_result;

    #[test]
    fn test_usage() {
        let (state, mut rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let chunk = core_testing::history_chunk("abc", "def", 5);
        assert_eq!(
            net_event_from_kademlia_result(
                &state,
                &mut rx,
                testing::kademlia_record_found(chunk.history_record_key())
            ),
            Some(p2p::NetEvent::HistoryRecordFound {
                id: chunk,
                value: vec![1, 2, 3],
            })
        );
        assert_eq!(
            net_event_from_kademlia_result(
                &state,
                &mut rx,
                testing::kademlia_record_found(kad::RecordKey::new(&"global/topic"))
            ),
            None
        );
    }
}

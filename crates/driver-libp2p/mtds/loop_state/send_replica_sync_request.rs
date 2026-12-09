use crate::swarm;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;

pub fn send_replica_sync_request<Payload: p2p::traits::Message>(
    state: &mut swarm::LoopState<Payload>,
    peer_id: &identity::PeerId,
    request: swarm::ReplicaWireRequest,
) {
    tracing::debug!(target: "p2p", peer = %peer_id, request = ?request, "zone sync request sent");
    let Ok(libp2p_id) = peer_id.parse::<libp2p::PeerId>() else {
        tracing::warn!(target: "p2p", peer = %peer_id, request = ?request, "p2p zone sync request dropped: invalid peer id");
        if state
            .event_tx
            .send(p2p::Event::Net(p2p::NetEvent::ReplicaSyncRequestFailed {
                from: peer_id.clone(),
                request: request.engine_request(),
            }))
            .is_err()
        {
            tracing::warn!(target: "p2p", peer = %peer_id, dropped = "zone sync failure", "p2p event channel closed");
        }
        return;
    };
    let request_id = state
        .swarm
        .behaviour_mut()
        .replica_sync
        .send_request(&libp2p_id, request.clone());
    state
        .replica_sync_requests_in_flight
        .insert(request_id, request);
}

#[cfg(test)]
mod tests {
    use super::send_replica_sync_request;
    use crate::swarm;
    use crate::testing;
    use freenet_libp2p_bevy_core::identity;
    use freenet_libp2p_bevy_core::p2p;

    #[test]
    fn test_usage() {
        let (mut state, mut rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let peer = identity::PeerId::from("not-a-peer-id");
        let request = swarm::ReplicaWireRequest::Replica {
            zone: identity::ZoneName::from("r"),
            page: 0,
        };
        send_replica_sync_request(&mut state, &peer, request);
        let Ok(p2p::Event::Net(p2p::NetEvent::ReplicaSyncRequestFailed { from, request: got })) =
            rx.try_recv()
        else {
            panic!("expected a zone sync failure");
        };
        assert_eq!(from, peer);
        assert_eq!(
            got,
            p2p::ReplicaRequest::Replica {
                zone: identity::ZoneName::from("r")
            }
        );
        assert!(state.replica_sync_requests_in_flight.is_empty());
    }
}

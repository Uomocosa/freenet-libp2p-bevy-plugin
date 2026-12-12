use crate::swarm;
use libp2p::request_response;
use vocabulary;

pub fn handle_replica_sync<Payload: vocabulary::GamePayload>(
    state: &mut swarm::LoopState<Payload>,
    peer: &libp2p::PeerId,
    message: request_response::Message<swarm::ReplicaWireRequest, swarm::ReplicaWireResponse>,
) {
    match message {
        request_response::Message::Request {
            request, channel, ..
        } => {
            tracing::debug!(target: "p2p", peer = %peer, request = ?request, "p2p replica request received");
            let from = vocabulary::PeerId(peer.to_string());
            match request {
                swarm::ReplicaWireRequest::Replica { zone, page } if page > 0 => {
                    let response = state.outbound_replica_pages.serve_page(&from, &zone, page);
                    if state
                        .swarm
                        .behaviour_mut()
                        .replica_sync
                        .send_response(channel, response)
                        .is_err()
                    {
                        tracing::warn!(target: "p2p", peer = %from, zone = %zone.as_str(), page, "p2p replica page response send failed");
                    }
                }
                swarm::ReplicaWireRequest::Replica { zone, .. } => {
                    let id = state.snapshot_replies.insert(channel);
                    state
                        .outbound_replica_pages
                        .remember(id, from.clone(), zone.clone());
                    let event = vocabulary::Incoming::Net(vocabulary::NetEvent::ReplicaRequest {
                        id,
                        from,
                        zone,
                    });
                    if state.event_tx.send(event).is_err() {
                        tracing::debug!(target: "p2p", peer = %peer, id = ?id, dropped = "replica request", "p2p event channel closed");
                    }
                }
                swarm::ReplicaWireRequest::Slice { zone, index } => {
                    let id = state.snapshot_replies.insert(channel);
                    let event =
                        vocabulary::Incoming::Net(vocabulary::NetEvent::ReplicaSliceRequest {
                            id,
                            from,
                            zone,
                            index,
                        });
                    if state.event_tx.send(event).is_err() {
                        tracing::debug!(target: "p2p", peer = %peer, id = ?id, dropped = "replica slice request", "p2p event channel closed");
                    }
                }
            }
        }
        request_response::Message::Response {
            request_id,
            response,
            ..
        } => {
            let Some(request) = state.replica_sync_requests_in_flight.remove(&request_id) else {
                tracing::debug!(target: "p2p", peer = %peer, request_id = ?request_id, "p2p snapshot response without a tracked request");
                return;
            };
            tracing::debug!(target: "p2p", peer = %peer, "snapshot response received");
            let from = vocabulary::PeerId(peer.to_string());
            match response {
                swarm::ReplicaWireResponse::Page {
                    zone,
                    page,
                    total,
                    data,
                } => {
                    state.handle_replica_page(&from, &request, zone, page, total, data);
                }
                swarm::ReplicaWireResponse::Missing { zone } => {
                    state
                        .inbound_replica_pages
                        .remove(&(from.clone(), zone.clone()));
                    let event = vocabulary::Incoming::Net(vocabulary::NetEvent::SnapshotMissing {
                        from,
                        zone,
                    });
                    if state.event_tx.send(event).is_err() {
                        tracing::debug!(target: "p2p", peer = %peer, dropped = "snapshot missing", "p2p event channel closed");
                    }
                }
                swarm::ReplicaWireResponse::Slice { zone, index, data } => {
                    let event = vocabulary::Incoming::Net(vocabulary::NetEvent::ReplicaSlice {
                        from,
                        zone,
                        index,
                        data,
                    });
                    if state.event_tx.send(event).is_err() {
                        tracing::debug!(target: "p2p", peer = %peer, dropped = "replica slice", "p2p event channel closed");
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use libp2p::request_response;

    use super::handle_replica_sync;
    use crate::swarm;
    use crate::testing;
    use leyline_protocols::p2p;
    use vocabulary;

    #[tokio::test]
    async fn test_usage() {
        let (mut state, mut rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let peer = libp2p::PeerId::random();
        let zone = vocabulary::ZoneName::from("zone-1");
        let request_id = state.swarm.behaviour_mut().replica_sync.send_request(
            &peer,
            swarm::ReplicaWireRequest::Replica {
                zone: zone.clone(),
                page: 0,
            },
        );
        state.replica_sync_requests_in_flight.insert(
            request_id,
            swarm::ReplicaWireRequest::Replica {
                zone: zone.clone(),
                page: 0,
            },
        );
        handle_replica_sync(
            &mut state,
            &peer,
            request_response::Message::Response {
                request_id,
                response: swarm::ReplicaWireResponse::Missing { zone: zone.clone() },
            },
        );
        assert!(matches!(
            rx.try_recv(),
            Ok(vocabulary::Incoming::Net(vocabulary::NetEvent::SnapshotMissing { zone: missing, .. }))
                if missing == zone
        ));
    }

    #[test]
    fn later_page_request_is_served_from_cache_without_an_engine_event() {
        let (mut state, mut rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let from = vocabulary::PeerId::from("peer-a");
        let zone = vocabulary::ZoneName::from("zone-1");
        let data = vec![7u8; 120 * 1024];
        let id = p2p::ReplyId(7);
        state
            .outbound_replica_pages
            .remember(id, from.clone(), zone.clone());
        let cached = state.outbound_replica_pages.cache(id, &zone, &data);
        assert_eq!(cached, Some(from.clone()));
        let response = state.outbound_replica_pages.serve_page(&from, &zone, 1);
        assert!(matches!(
            response,
            swarm::ReplicaWireResponse::Page {
                page: 1,
                total: 3,
                ref data,
                ..
            } if data.len() == 48 * 1024
        ));
        assert!(rx.try_recv().is_err());
    }

    #[tokio::test]
    async fn last_page_of_an_incoming_replica_emits_one_joined_replica() {
        let (mut state, mut rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let peer = libp2p::PeerId::random();
        let from = vocabulary::PeerId(peer.to_string());
        let zone = vocabulary::ZoneName::from("zone-1");
        let data: Vec<u8> = (0..120 * 1024)
            .map(|index| u8::try_from(index % 251).expect("byte"))
            .collect();
        let pages = swarm::swarm_loop::ReplicaPages::from(data.as_slice());
        for page in 0..3 {
            let request_id = state.swarm.behaviour_mut().replica_sync.send_request(
                &peer,
                swarm::ReplicaWireRequest::Replica {
                    zone: zone.clone(),
                    page,
                },
            );
            state.replica_sync_requests_in_flight.insert(
                request_id,
                swarm::ReplicaWireRequest::Replica {
                    zone: zone.clone(),
                    page,
                },
            );
            handle_replica_sync(
                &mut state,
                &peer,
                request_response::Message::Response {
                    request_id,
                    response: swarm::ReplicaWireResponse::Page {
                        zone: zone.clone(),
                        page,
                        total: 3,
                        data: pages.page(page).expect("page"),
                    },
                },
            );
            if page < 2 {
                assert!(rx.try_recv().is_err());
            }
        }
        let Ok(vocabulary::Incoming::Net(vocabulary::NetEvent::Replica {
            from: got_from,
            zone: got_zone,
            data: got_data,
        })) = rx.try_recv()
        else {
            panic!("expected one joined replica");
        };
        assert_eq!(got_from, from);
        assert_eq!(got_zone, zone);
        assert_eq!(got_data, data);
        assert!(rx.try_recv().is_err());
    }
}

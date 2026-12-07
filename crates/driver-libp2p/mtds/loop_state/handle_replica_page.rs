use crate::swarm;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;

pub fn handle_replica_page<Payload: p2p::traits::Message>(
    state: &mut swarm::LoopState<Payload>,
    from: &identity::PeerId,
    request: &swarm::ReplicaWireRequest,
    zone: identity::ZoneName,
    page: u32,
    total: u32,
    data: Vec<u8>,
) {
    let key = (from.clone(), zone.clone());
    if total == 0 || page >= total {
        state.inbound_replica_pages.remove(&key);
        state
            .event_tx
            .send(p2p::Event::Libp2p(
                p2p::Libp2pEvent::ReplicaSyncRequestFailed {
                    from: from.clone(),
                    request: request.engine_request(),
                },
            ))
            .ok();
        return;
    }
    let entry = state.inbound_replica_pages.entry(key.clone()).or_default();
    entry.insert(page, total, data);
    if let Some(data) = entry.join() {
        state.inbound_replica_pages.remove(&key);
        state
            .event_tx
            .send(p2p::Event::Libp2p(p2p::Libp2pEvent::Replica {
                from: from.clone(),
                zone,
                data,
            }))
            .ok();
    } else if let Some(next_missing) = entry.next_missing() {
        state.send_replica_sync_request(
            from,
            swarm::ReplicaWireRequest::Replica {
                zone,
                page: next_missing,
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::handle_replica_page;
    use crate::swarm;
    use crate::testing;
    use freenet_libp2p_bevy_core::identity;
    use freenet_libp2p_bevy_core::p2p;

    #[test]
    fn test_usage() {
        let (mut state, mut rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let from = identity::PeerId::from("peer-a");
        let zone = identity::ZoneName::from("zone-1");
        let request = swarm::ReplicaWireRequest::Replica {
            zone: zone.clone(),
            page: 0,
        };
        handle_replica_page(&mut state, &from, &request, zone.clone(), 0, 0, vec![]);
        let Ok(p2p::Event::Libp2p(p2p::Libp2pEvent::ReplicaSyncRequestFailed { request, .. })) =
            rx.try_recv()
        else {
            panic!("expected failure");
        };
        assert_eq!(request, p2p::ReplicaRequest::Replica { zone });
    }
}

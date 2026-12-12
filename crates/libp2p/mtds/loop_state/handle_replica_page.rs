use crate::swarm;
use vocabulary;

pub fn handle_replica_page<Payload: vocabulary::GamePayload>(
    state: &mut swarm::LoopState<Payload>,
    from: &vocabulary::PeerId,
    request: &swarm::ReplicaWireRequest,
    zone: vocabulary::ZoneName,
    page: u32,
    total: u32,
    data: Vec<u8>,
) {
    let key = (from.clone(), zone.clone());
    if total == 0 || page >= total {
        state.inbound_replica_pages.remove(&key);
        state
            .event_tx
            .send(vocabulary::Incoming::Net(
                vocabulary::NetEvent::ReplicaSyncRequestFailed {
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
            .send(vocabulary::Incoming::Net(vocabulary::NetEvent::Replica {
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

    use vocabulary;

    #[test]
    fn test_usage() {
        let (mut state, mut rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let from = vocabulary::PeerId::from("peer-a");
        let zone = vocabulary::ZoneName::from("zone-1");
        let request = swarm::ReplicaWireRequest::Replica {
            zone: zone.clone(),
            page: 0,
        };
        handle_replica_page(&mut state, &from, &request, zone.clone(), 0, 0, vec![]);
        let Ok(vocabulary::Incoming::Net(vocabulary::NetEvent::ReplicaSyncRequestFailed {
            request,
            ..
        })) = rx.try_recv()
        else {
            panic!("expected failure");
        };
        assert_eq!(request, vocabulary::ReplicaRequest::Replica { zone });
    }
}

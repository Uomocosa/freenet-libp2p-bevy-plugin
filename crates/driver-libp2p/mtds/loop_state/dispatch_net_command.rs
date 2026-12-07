use crate::swarm;
use freenet_libp2p_bevy_core::p2p;
use libp2p::gossipsub;
use libp2p::swarm::dial_opts::PeerCondition;

pub fn dispatch_net_command<Payload: p2p::traits::Message>(
    state: &mut swarm::LoopState<Payload>,
    command: p2p::NetCommand,
) {
    match command {
        p2p::NetCommand::Dial(peer) => {
            state.dial_peer(
                &peer.id,
                &peer.addrs,
                PeerCondition::DisconnectedAndNotDialing,
            );
        }
        p2p::NetCommand::AddReachablePeer(peer) => state.seed_kad_peer(&peer.id, &peer.addrs),
        p2p::NetCommand::PutHistoryRecord { id, value, ttl } => {
            state.put_history_record(&id, value, ttl);
        }
        p2p::NetCommand::GetHistoryRecord { id } => {
            let key = libp2p::kad::RecordKey::new(&id.history_record_key());
            state.swarm.behaviour_mut().kademlia.get_record(key);
        }
        p2p::NetCommand::MeasureHistoryStore => {
            let bytes_by_prefix = state.measure_history_store();
            state
                .event_tx
                .send(p2p::Event::Libp2p(p2p::Libp2pEvent::HistoryStoreMeasured {
                    bytes_by_prefix,
                }))
                .ok();
        }
        p2p::NetCommand::RemoveHistoryRecords { prefix } => state.remove_history_records(&prefix),
        p2p::NetCommand::Subscribe { topic } => {
            let _ = state
                .swarm
                .behaviour_mut()
                .gossipsub
                .subscribe(&gossipsub::IdentTopic::new(topic.as_str()));
        }
        p2p::NetCommand::Unsubscribe { topic } => {
            let _ = state
                .swarm
                .behaviour_mut()
                .gossipsub
                .unsubscribe(&gossipsub::IdentTopic::new(topic.as_str()));
        }
        p2p::NetCommand::SubscribeZone { zone } => state.subscribe_zone(zone),
        p2p::NetCommand::UnsubscribeZone { zone } => state.unsubscribe_zone(&zone),
        p2p::NetCommand::WatchZone { zone } => state.watch_zone(zone),
        p2p::NetCommand::UnwatchZone { zone } => state.unwatch_zone(&zone),
        p2p::NetCommand::FetchReplica { peer_id, zone } => {
            state
                .inbound_replica_pages
                .remove(&(peer_id.clone(), zone.clone()));
            state.send_replica_sync_request(
                &peer_id,
                swarm::ReplicaWireRequest::Replica { zone, page: 0 },
            );
        }
        p2p::NetCommand::FetchReplicaSlice {
            peer_id,
            zone,
            index,
        } => state
            .send_replica_sync_request(&peer_id, swarm::ReplicaWireRequest::Slice { zone, index }),
        p2p::NetCommand::RespondReplicaRequest { id, response } => {
            tracing::debug!(target: "p2p", id = ?id, "snapshot respond requested");
            let Some(channel) = state.snapshot_replies.remove(id) else {
                return;
            };
            let wire_response = match response {
                p2p::ReplicaResponse::Replica { zone, data } => {
                    let Some(from) = state.outbound_replica_pages.cache(id, &zone, &data) else {
                        return;
                    };
                    state.outbound_replica_pages.serve_page(&from, &zone, 0)
                }
                p2p::ReplicaResponse::Missing { zone } => {
                    swarm::ReplicaWireResponse::Missing { zone }
                }
                p2p::ReplicaResponse::Slice { zone, index, data } => {
                    swarm::ReplicaWireResponse::Slice { zone, index, data }
                }
            };
            let _ = state
                .swarm
                .behaviour_mut()
                .replica_sync
                .send_response(channel, wire_response);
        }
        p2p::NetCommand::Publish { topic, data } => state.publish_gossip(&topic, data),
        p2p::NetCommand::PeerExchange { peer_id, data } => {
            if let Ok(libp2p_id) = peer_id.parse::<libp2p::PeerId>() {
                state
                    .swarm
                    .behaviour_mut()
                    .peer_exchange
                    .send_request(&libp2p_id, data);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use libp2p::gossipsub::IdentTopic;

    use super::dispatch_net_command;
    use crate::testing;
    use freenet_libp2p_bevy_core::identity;
    use freenet_libp2p_bevy_core::p2p;

    #[tokio::test]
    async fn test_usage() {
        let (mut state, _rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let topic = identity::Topic::from("global/topic");
        dispatch_net_command(
            &mut state,
            p2p::NetCommand::Subscribe {
                topic: topic.clone(),
            },
        );
        let hash = IdentTopic::new(topic.as_str()).hash();
        assert!(
            state
                .swarm
                .behaviour()
                .gossipsub
                .topics()
                .any(|t| *t == hash)
        );
    }
}

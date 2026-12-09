use crate::swarm;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;
use libp2p::identify;
use libp2p::kad;
use libp2p::mdns;
use libp2p::relay;
use libp2p::request_response;
use libp2p::swarm::SwarmEvent;

pub fn handle_swarm_event<Payload: p2p::traits::Message>(
    state: &mut swarm::LoopState<Payload>,
    event: SwarmEvent<swarm::behaviour::BehaviourEvent<Payload>>,
) {
    match event {
        SwarmEvent::NewListenAddr { address, .. } => {
            state
                .listen_addrs
                .push(identity::PeerAddr(address.to_string()));
            if state.ready_deadline.is_none() {
                let now = tokio::time::Instant::now();
                state.ready_deadline = now.checked_add(state.ready_debounce);
            }
        }
        SwarmEvent::Behaviour(swarm::behaviour::BehaviourEvent::RequestResponse(
            request_response::Event::Message { peer, message, .. },
        )) => {
            state.handle_message(&peer, message);
        }
        SwarmEvent::Behaviour(swarm::behaviour::BehaviourEvent::PeerExchange(
            request_response::Event::Message { peer, message, .. },
        )) => {
            state.handle_peer_exchange(&peer, message);
        }
        SwarmEvent::Behaviour(swarm::behaviour::BehaviourEvent::ReplicaSync(
            request_response::Event::Message { peer, message, .. },
        )) => {
            state.handle_replica_sync(&peer, message);
        }
        SwarmEvent::Behaviour(swarm::behaviour::BehaviourEvent::ReplicaSync(
            request_response::Event::OutboundFailure {
                peer,
                request_id,
                error,
                ..
            },
        )) => {
            tracing::warn!(target: "p2p", peer = %peer, request_id = ?request_id, error = %error, "p2p zone sync request failed");
            let Some(request) = state.replica_sync_requests_in_flight.remove(&request_id) else {
                tracing::debug!(target: "p2p", peer = %peer, "zone sync failure without a tracked request");
                return;
            };
            let from = identity::PeerId(peer.to_string());
            if let swarm::ReplicaWireRequest::Replica { ref zone, .. } = request {
                state
                    .inbound_replica_pages
                    .remove(&(from.clone(), zone.clone()));
            }
            if state
                .event_tx
                .send(p2p::Event::Net(p2p::NetEvent::ReplicaSyncRequestFailed {
                    from,
                    request: request.engine_request(),
                }))
                .is_err()
            {
                tracing::warn!(target: "p2p", peer = %peer, dropped = "zone sync failure", "p2p event channel closed");
            }
        }
        SwarmEvent::Behaviour(swarm::behaviour::BehaviourEvent::Kademlia(
            kad::Event::OutboundQueryProgressed { result, .. },
        )) => {
            tracing::debug!(target: "p2p", result = ?result, "p2p kademlia query routed");
            state.handle_kademlia_query_result(result);
        }
        SwarmEvent::Behaviour(swarm::behaviour::BehaviourEvent::Gossipsub(gossip_event)) => {
            state.handle_gossipsub(gossip_event);
        }
        SwarmEvent::Behaviour(swarm::behaviour::BehaviourEvent::RelayClient(
            relay::client::Event::ReservationReqAccepted { relay_peer_id, .. },
        )) => {
            if state
                .event_tx
                .send(p2p::Event::Net(p2p::NetEvent::RelayReserved {
                    relay_peer_id: identity::PeerId(relay_peer_id.to_string()),
                }))
                .is_err()
            {
                tracing::debug!(target: "p2p", peer = %relay_peer_id, dropped = "relay reserved", "p2p event channel closed");
            }
        }
        SwarmEvent::Behaviour(swarm::behaviour::BehaviourEvent::Identify(
            identify::Event::Received { peer_id, info, .. },
        )) => {
            tracing::debug!(target: "p2p", peer = %peer_id, listen_addrs = info.listen_addrs.len(), "p2p identify received");
            state.handle_identify(&peer_id, &info);
        }
        SwarmEvent::Behaviour(swarm::behaviour::BehaviourEvent::Mdns(mdns::Event::Discovered(
            peers,
        ))) => {
            tracing::debug!(target: "p2p", discovered = peers.len(), "p2p mdns peers discovered");
            state.dial_mdns_peers(peers);
        }
        event
        @ (SwarmEvent::ConnectionEstablished { .. } | SwarmEvent::ConnectionClosed { .. }) => {
            state.note_connection(event);
        }
        SwarmEvent::OutgoingConnectionError { peer_id, error, .. } => {
            state.note_dial_failure(peer_id, &error);
        }
        _ => {
            tracing::trace!(target: "p2p", reason = "unhandled swarm event variant", "p2p swarm event ignored");
        }
    }
}

#[cfg(test)]
mod tests {
    use libp2p::core::transport::ListenerId;
    use libp2p::swarm::SwarmEvent;

    use super::handle_swarm_event;
    use crate::testing;

    #[tokio::test]
    async fn test_usage() {
        let (mut state, _rx) = testing::loop_state::<u32>().expect("swarm loop state");
        handle_swarm_event(
            &mut state,
            SwarmEvent::NewListenAddr {
                listener_id: ListenerId::next(),
                address: "/ip4/127.0.0.1/tcp/4001".parse().expect("multiaddr"),
            },
        );
        assert_eq!(state.listen_addrs.len(), 1);
    }
}

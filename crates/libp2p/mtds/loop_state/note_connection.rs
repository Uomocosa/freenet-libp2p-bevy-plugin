use crate::swarm;
use crate::swarm::traits::ConnectionKindOf;
use libp2p::swarm::SwarmEvent;
use vocabulary;

pub fn note_connection<Payload: vocabulary::GamePayload>(
    state: &swarm::LoopState<Payload>,
    event: SwarmEvent<swarm::behaviour::BehaviourEvent<Payload>>,
) {
    match event {
        SwarmEvent::ConnectionEstablished {
            peer_id,
            connection_id,
            endpoint,
            num_established,
            ..
        } => {
            swarm::LoopState::<Payload>::log_established(&peer_id, connection_id, &endpoint);
            let kind = endpoint.get_remote_address().connection_kind_of();
            let peer = vocabulary::PeerId(peer_id.to_string());
            if state
                .event_tx
                .send(vocabulary::Incoming::Net(
                    vocabulary::NetEvent::ConnectionEstablished {
                        peer_id: peer.clone(),
                        kind,
                    },
                ))
                .is_err()
            {
                tracing::debug!(
                    target: "p2p",
                    peer = %peer,
                    dropped = "connection established",
                    "p2p event channel closed"
                );
            }
            if num_established.get() == 1 {
                tracing::info!(target: "p2p", peer = %peer, "p2p peer connected");
                if state
                    .event_tx
                    .send(vocabulary::Incoming::Net(
                        vocabulary::NetEvent::PeerConnected(peer.clone()),
                    ))
                    .is_err()
                {
                    tracing::debug!(
                        target: "p2p",
                        peer = %peer,
                        dropped = "peer connected",
                        "p2p event channel closed"
                    );
                }
            }
        }
        SwarmEvent::ConnectionClosed {
            peer_id,
            connection_id,
            endpoint,
            num_established,
            cause,
            ..
        } => {
            state.log_closed(
                &peer_id,
                connection_id,
                &endpoint,
                num_established,
                cause.as_ref(),
            );
            if num_established == 0 {
                tracing::info!(
                    target: "p2p",
                    peer = %peer_id,
                    cause = ?cause,
                    "p2p peer disconnected"
                );
                if state
                    .event_tx
                    .send(vocabulary::Incoming::Net(
                        vocabulary::NetEvent::PeerDisconnected(vocabulary::PeerId(
                            peer_id.to_string(),
                        )),
                    ))
                    .is_err()
                {
                    tracing::debug!(
                        target: "p2p",
                        peer = %peer_id,
                        dropped = "peer disconnected",
                        "p2p event channel closed"
                    );
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use libp2p::core::transport::ListenerId;
    use libp2p::swarm::SwarmEvent;

    use super::note_connection;
    use crate::testing;

    #[tokio::test]
    async fn test_usage() {
        let (state, _rx) = testing::loop_state::<u32>().expect("swarm loop state");
        note_connection(
            &state,
            SwarmEvent::NewListenAddr {
                listener_id: ListenerId::next(),
                address: "/ip4/127.0.0.1/tcp/4002".parse().expect("multiaddr"),
            },
        );
        assert_eq!(state.listen_addrs, Vec::new());
    }
}

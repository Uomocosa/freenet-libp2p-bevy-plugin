use crate::swarm;
use libp2p::request_response;
use vocabulary;

pub fn handle_peer_exchange<Payload: vocabulary::GamePayload>(
    state: &mut swarm::LoopState<Payload>,
    peer: &libp2p::PeerId,
    message: request_response::Message<Vec<u8>, Vec<u8>>,
) {
    if let request_response::Message::Request {
        request, channel, ..
    } = message
    {
        state
            .event_tx
            .send(vocabulary::Incoming::Net(
                vocabulary::NetEvent::PeerExchange {
                    from: vocabulary::PeerId(peer.to_string()),
                    data: request,
                },
            ))
            .ok();
        let _ = state
            .swarm
            .behaviour_mut()
            .peer_exchange
            .send_response(channel, Vec::new());
    }
}

#[cfg(test)]
mod tests {
    use libp2p::request_response;

    use super::handle_peer_exchange;
    use crate::testing;

    #[tokio::test]
    async fn test_usage() {
        let (mut state, mut rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let peer = libp2p::PeerId::random();
        let request_id = state
            .swarm
            .behaviour_mut()
            .peer_exchange
            .send_request(&peer, vec![1]);
        let forwarded = {
            handle_peer_exchange(
                &mut state,
                &peer,
                request_response::Message::Response {
                    request_id,
                    response: vec![2],
                },
            );
            rx.try_recv()
        };
        assert!(forwarded.is_err());
    }
}

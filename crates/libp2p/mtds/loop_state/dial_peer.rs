use crate::swarm;
use leyline_protocols::p2p;
use libp2p::swarm::dial_opts::{DialOpts, PeerCondition};
use vocabulary;

pub fn dial_peer<Payload: vocabulary::GamePayload>(
    state: &mut swarm::LoopState<Payload>,
    peer_id: &vocabulary::PeerId,
    addrs: &[vocabulary::PeerAddr],
    condition: PeerCondition,
) {
    let multiaddrs: Vec<libp2p::Multiaddr> = addrs.iter().filter_map(|a| a.parse().ok()).collect();
    if multiaddrs.is_empty() {
        return;
    }
    if let Ok(libp2p_id) = peer_id.parse::<libp2p::PeerId>() {
        let opts = DialOpts::peer_id(libp2p_id)
            .condition(condition)
            .addresses(multiaddrs)
            .override_dial_concurrency_factor(p2p::DIAL_CONCURRENCY_FACTOR)
            .build();
        if let Err(e) = state.swarm.dial(opts) {
            state
                .event_tx
                .send(vocabulary::Incoming::Net(
                    vocabulary::NetEvent::DialFailed {
                        peer_id: peer_id.clone(),
                        reason: e.to_string(),
                    },
                ))
                .ok();
        }
        return;
    }
    for addr in multiaddrs {
        let _ = state.swarm.dial(addr);
    }
}

#[cfg(test)]
mod tests {
    use super::dial_peer;
    use libp2p::swarm::dial_opts::PeerCondition;

    use crate::testing;

    use vocabulary;

    #[tokio::test]
    async fn test_usage() {
        let (mut state, mut rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let peer = vocabulary::PeerId(libp2p::PeerId::random().to_string());
        let addrs = vec![vocabulary::PeerAddr::from("/ip4/127.0.0.1/tcp/9")];
        let gentle = PeerCondition::DisconnectedAndNotDialing;
        dial_peer(&mut state, &peer, &addrs, gentle);
        assert!(rx.try_recv().is_err());
        dial_peer(&mut state, &peer, &addrs, PeerCondition::Always);
        assert!(rx.try_recv().is_err());
        let failure = {
            dial_peer(&mut state, &peer, &addrs, gentle);
            rx.try_recv()
        };
        assert!(matches!(
            failure,
            Ok(vocabulary::Incoming::Net(
                vocabulary::NetEvent::DialFailed { .. }
            ))
        ));
    }
}

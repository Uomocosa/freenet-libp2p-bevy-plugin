use crate::swarm;
use freenet_libp2p_bevy_core::p2p;
use libp2p::swarm::dial_opts::{DialOpts, PeerCondition};

pub fn dial_mdns_peers<Payload: p2p::traits::Message>(
    state: &mut swarm::LoopState<Payload>,
    peers: Vec<(libp2p::PeerId, libp2p::Multiaddr)>,
) {
    for (peer, addr) in peers {
        if !state.mode.matches_transport(&addr) {
            tracing::trace!(target: "p2p", peer = %peer, addr = %addr, reason = "transport mismatch", "p2p mdns peer skipped");
            continue;
        }
        let opts = DialOpts::peer_id(peer)
            .condition(PeerCondition::DisconnectedAndNotDialing)
            .addresses(vec![addr])
            .build();
        tracing::debug!(target: "p2p", peer = %peer, "p2p mdns dial attempted");
        if let Err(error) = state.swarm.dial(opts) {
            tracing::debug!(target: "p2p", peer = %peer, error = %error, "p2p mdns dial failed");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::dial_mdns_peers;
    use crate::testing;

    #[tokio::test]
    async fn test_usage() {
        let (mut state, _rx) = testing::loop_state::<u32>().expect("swarm loop state");
        dial_mdns_peers(&mut state, Vec::new());
        assert_eq!(state.swarm.connected_peers().count(), 0);
    }
}

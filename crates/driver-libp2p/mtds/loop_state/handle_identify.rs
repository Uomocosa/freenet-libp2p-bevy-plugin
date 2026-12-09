use libp2p::identify;

use crate::swarm;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;

pub fn handle_identify<Payload: p2p::traits::Message>(
    state: &swarm::LoopState<Payload>,
    peer_id: &libp2p::PeerId,
    info: &identify::Info,
) {
    if state
        .event_tx
        .send(p2p::Event::Net(p2p::NetEvent::ObservedAddr(
            identity::PeerAddr(info.observed_addr.to_string()),
        )))
        .is_err()
    {
        tracing::debug!(target: "p2p", peer = %peer_id, dropped = "observed address", "p2p event channel closed");
    }
    let reported: Vec<identity::PeerAddr> = info
        .listen_addrs
        .iter()
        .map(|addr| identity::PeerAddr::from(addr.to_string()))
        .collect();
    let dialable = identity::PeerAddr::dialable(reported);
    tracing::debug!(target: "p2p", peer = %peer_id, reported = info.listen_addrs.len(), dialable = dialable.len(), "p2p identify addresses evaluated");
    if dialable.is_empty() {
        return;
    }
    if state
        .event_tx
        .send(p2p::Event::Net(p2p::NetEvent::PeerListenAddrs {
            peer_id: identity::PeerId::from(peer_id.to_string()),
            addrs: dialable,
        }))
        .is_err()
    {
        tracing::debug!(target: "p2p", peer = %peer_id, dropped = "peer listen addrs", "p2p event channel closed");
    }
}

#[cfg(test)]
mod tests {
    use libp2p::identify;

    use super::handle_identify;
    use crate::testing;
    use freenet_libp2p_bevy_core::identity;
    use freenet_libp2p_bevy_core::p2p;

    #[test]
    fn test_usage() {
        let (state, mut rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let info = identify::Info {
            public_key: libp2p::identity::Keypair::generate_ed25519().public(),
            protocol_version: "test/1".to_string(),
            agent_version: "test".to_string(),
            listen_addrs: Vec::new(),
            protocols: Vec::new(),
            observed_addr: "/ip4/1.2.3.4/tcp/4001".parse().expect("multiaddr"),
            signed_peer_record: None,
        };
        let peer_id = libp2p::PeerId::random();
        let observed = {
            handle_identify(&state, &peer_id, &info);
            rx.try_recv()
        };
        assert!(matches!(
            observed,
            Ok(p2p::Event::Net(p2p::NetEvent::ObservedAddr(addr)))
                if addr == identity::PeerAddr::from("/ip4/1.2.3.4/tcp/4001")
        ));
    }
}

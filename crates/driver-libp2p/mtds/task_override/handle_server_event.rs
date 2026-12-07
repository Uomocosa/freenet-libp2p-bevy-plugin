use crate::swarm;
use freenet_libp2p_bevy_core::p2p;
use freenet_libp2p_bevy_core::testing as core_testing;

pub fn handle_server_event<Payload: p2p::traits::Message>(
    task: &swarm::TaskOverride<Payload>,
    subscriptions: &p2p::ZoneSubscriptions,
    event: p2p::Libp2pEvent,
    events: &tokio::sync::mpsc::UnboundedSender<p2p::Event<Payload>>,
) {
    let _ = task.orchestrator_port;
    events
        .send(core_testing::FakeWire::server_event(subscriptions, event))
        .ok();
}

#[cfg(test)]
mod tests {
    use super::handle_server_event;
    use crate::swarm;
    use freenet_libp2p_bevy_core::identity;
    use freenet_libp2p_bevy_core::p2p;

    #[test]
    fn test_usage() {
        let task = swarm::TaskOverride::<u8> {
            orchestrator_port: 1,
            peer: identity::Peer {
                id: identity::PeerId::from("peer"),
                addrs: Vec::new(),
            },
            marker: std::marker::PhantomData,
        };
        let (event_tx, mut event_rx) = tokio::sync::mpsc::unbounded_channel();
        let forwarded = {
            handle_server_event(
                &task,
                &p2p::ZoneSubscriptions::new(identity::GameId::from("game")),
                p2p::Libp2pEvent::PeerConnected(identity::PeerId::from("peer")),
                &event_tx,
            );
            event_rx.try_recv()
        };
        assert!(matches!(
            forwarded,
            Ok(p2p::Event::Libp2p(p2p::Libp2pEvent::PeerConnected(_)))
        ));
    }
}

use bevy::prelude::App;

use crate::mtds;
use crate::p2p;
use crate::testing;

pub struct NetPeer<Payload: p2p::traits::Message> {
    pub app: App,
    pub endpoint: testing::sim::PeerEndpoint<Payload>,
}

impl<Payload: p2p::traits::Message> NetPeer<Payload> {
    pub fn receive(&mut self, at_step: u64, event: p2p::Libp2pEvent) {
        let event = mtds::swarm_task_override::server_event::<Payload>(&self.endpoint.zones, event);
        self.endpoint.enqueue(at_step, event);
    }

    pub fn flush_and_update(&mut self, now_step: u64) {
        self.endpoint.flush_due(now_step);
        self.app.update();
    }
}

#[cfg(test)]
mod tests {
    use super::NetPeer;
    use crate::identity;
    use crate::p2p;
    use crate::plugin;
    use crate::testing;

    #[test]
    fn test_usage() {
        let slot = testing::EndpointSlot::<testing::DummyMessage>::default();
        let mut app = testing::TestApp::new();
        app.insert_resource(p2p::DriverOverride::<testing::DummyMessage>(Box::new(
            testing::Driver(slot.clone()),
        )));
        app.add_plugins(plugin::P2PPlugin(
            plugin::Config::<testing::DummyMessage>::new(
                p2p::TransportMode::Both,
                p2p::MdnsMode::Disabled,
            ),
        ));
        let endpoint =
            testing::PeerEndpoint::try_from_slot(&slot, testing::peer("a", &[])).expect("endpoint");
        let mut peer = NetPeer {
            app: app.into(),
            endpoint,
        };
        peer.receive(
            0,
            p2p::Libp2pEvent::PeerConnected(identity::PeerId::from("b")),
        );
        peer.flush_and_update(0);
        let pending = peer
            .app
            .world()
            .resource::<p2p::PendingEvents<testing::DummyMessage>>();
        assert!(matches!(
            pending.as_slice(),
            [p2p::Event::Libp2p(p2p::Libp2pEvent::PeerConnected(_))]
        ));
    }
}

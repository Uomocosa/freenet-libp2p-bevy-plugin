use std::time::Duration;

use bevy::prelude::App;
use bevy::time::TimeUpdateStrategy;
use lele_bevy_state_machine::Now;
use lele_bevy_state_machine::testing::FrozenClock;

use crate::identity;
use crate::p2p;
use crate::plugin;
use crate::testing;

pub fn add_peer_with<Payload: p2p::traits::Message>(
    net: &mut testing::sim::Net<Payload>,
    peer: identity::Peer,
    app: App,
    extra_plugins: impl FnOnce(&mut App),
) {
    let slot = testing::EndpointSlot::<Payload>::default();
    let mut app = app;
    app.insert_resource(FrozenClock);
    app.insert_resource(Now(net.clock));
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        net.step_millis,
    )));
    app.insert_resource(p2p::DriverOverride::<Payload>(Box::new(testing::Driver(
        slot.clone(),
    ))));
    app.add_plugins(plugin::P2PPlugin(
        plugin::Config::<Payload>::new(p2p::TransportMode::Both, p2p::MdnsMode::Disabled)
            .with_game(net.router.router.game.clone()),
    ));
    extra_plugins(&mut app);
    let Some(mut endpoint) = testing::PeerEndpoint::try_from_slot(&slot, peer) else {
        return;
    };
    endpoint.enqueue(
        net.step,
        p2p::Event::Libp2p(p2p::Libp2pEvent::Ready(endpoint.peer.clone())),
    );
    net.router.router.register_peer(&endpoint.peer);
    let id = endpoint.peer.id.clone();
    net.peers
        .insert(id, testing::sim::NetPeer { app, endpoint });
}

#[cfg(test)]
mod tests {
    use super::add_peer_with;
    use crate::identity;
    use crate::testing;

    #[test]
    fn test_usage() {
        let mut net =
            testing::sim::Net::<testing::DummyMessage>::new(identity::GameId::from("game"));
        let peer = testing::peer("a", &[]);
        add_peer_with(
            &mut net,
            peer.clone(),
            testing::TestApp::new().into(),
            |app| {
                app.init_resource::<testing::KeyValueMap>();
            },
        );
        assert!(net.app(&peer.id).is_some());
        assert!(
            net.app(&peer.id)
                .expect("app")
                .world()
                .get_resource::<testing::KeyValueMap>()
                .is_some()
        );
    }
}

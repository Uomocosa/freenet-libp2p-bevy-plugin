use std::marker::PhantomData;

use bevy::prelude::*;

use crate::identity;
use crate::p2p;
use crate::peers;

pub struct NetPlugin<Payload: p2p::traits::Message> {
    pub game: identity::GameId,
    pub marker: PhantomData<Payload>,
}

impl<Payload: p2p::traits::Message> NetPlugin<Payload> {
    #[must_use]
    pub const fn new(game: identity::GameId) -> Self {
        Self {
            game,
            marker: PhantomData,
        }
    }
}

#[rustfmt::skip]
impl<Payload: p2p::traits::Message> bevy::prelude::Plugin for NetPlugin<Payload> {
    fn build(&self, app: &mut App) {
        if let Some(p2p::DriverOverride(driver)) =
            app.world_mut().remove_resource::<p2p::DriverOverride<Payload>>()
        {
            driver.start(self.game.clone(), app);
        }
        app.insert_resource(p2p::PendingEvents::<Payload>::default());
        app.insert_resource(p2p::PendingCommands::<Payload>::default());
        app.add_message::<p2p::NetCommand>();
        app.add_message::<p2p::Libp2pEvent>();
        app.insert_resource(p2p::LocalPeer::default());
        app.insert_resource(p2p::ObservedAddr::default());
        app.add_systems(
            PreUpdate,
            p2p::bevy_systems::poll_p2p_events::<Payload>.in_set(p2p::P2PSet::Poll),
        );
        app.add_systems(
            Last,
            p2p::bevy_systems::send_net_commands::<Payload>.in_set(p2p::P2PSet::Send),
        );
        app.add_plugins(peers::TrackingPlugin);
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use super::NetPlugin;
    use crate::identity;
    use crate::p2p;
    use crate::testing;

    #[test]
    fn test_usage() {
        let mut app = testing::TestApp::new().with_plugin(NetPlugin::<testing::DummyMessage>::new(
            identity::GameId::from("test"),
        ));
        app.update();
        assert!(
            app.world()
                .get_resource::<p2p::PendingEvents<testing::DummyMessage>>()
                .is_some()
        );
        assert!(
            app.world()
                .get_resource::<p2p::PendingCommands<testing::DummyMessage>>()
                .is_some()
        );
        assert!(
            app.world()
                .get_resource::<Messages<p2p::NetCommand>>()
                .is_some()
        );
        assert!(
            app.world()
                .get_resource::<Messages<p2p::Libp2pEvent>>()
                .is_some()
        );
        assert!(app.world().get_resource::<p2p::LocalPeer>().is_some());
        assert!(app.world().get_resource::<p2p::ObservedAddr>().is_some());
        assert!(
            app.world()
                .get_resource::<p2p::Link<testing::DummyMessage>>()
                .is_none()
        );
    }

    #[test]
    fn driver_override_starts_the_driver() {
        let slot = testing::EndpointSlot::<testing::DummyMessage>::default();
        let mut app = testing::TestApp::new();
        app.insert_resource(p2p::DriverOverride::<testing::DummyMessage>(Box::new(
            testing::Driver(slot.clone()),
        )));
        app.add_plugins(NetPlugin::<testing::DummyMessage>::new(
            identity::GameId::from("test"),
        ));
        app.update();
        assert!(
            app.world()
                .get_resource::<p2p::Link<testing::DummyMessage>>()
                .is_some()
        );
        let endpoint = slot.take_endpoint().expect("the driver started");
        assert_eq!(endpoint.game, identity::GameId::from("test"));
    }
}

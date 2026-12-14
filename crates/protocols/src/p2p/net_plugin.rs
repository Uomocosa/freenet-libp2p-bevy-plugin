use std::marker::PhantomData;

use bevy::prelude::*;

use crate::p2p;
use crate::peers;
use vocabulary;

pub struct NetPlugin<Payload: vocabulary::GamePayload> {
    pub game: vocabulary::GameId,
    pub marker: PhantomData<Payload>,
}

impl<Payload: vocabulary::GamePayload> NetPlugin<Payload> {
    #[must_use]
    pub const fn new(game: vocabulary::GameId) -> Self {
        Self {
            game,
            marker: PhantomData,
        }
    }
}

#[rustfmt::skip]
impl<Payload: vocabulary::GamePayload> bevy::prelude::Plugin for NetPlugin<Payload> {
    fn build(&self, app: &mut App) {
        if let Some(vocabulary::ChosenDriver(driver)) =
            app.world_mut().remove_resource::<vocabulary::ChosenDriver<Payload>>()
        {
            driver.start(self.game.clone(), app.world_mut());
        }
        app.insert_resource(p2p::PendingEvents::<Payload>::default());
        app.insert_resource(p2p::PendingCommands::<Payload>::default());
        app.add_message::<vocabulary::NetCommand>();
        app.add_message::<vocabulary::NetEvent>();
        app.insert_resource(vocabulary::LocalPeer::default());
        app.insert_resource(p2p::ObservedAddr::default());
        app.add_systems(
            PreUpdate,
            p2p::bevy_systems::poll_p2p_events::<Payload>.in_set(p2p::MailboxIo::Poll),
        );
        app.add_systems(
            Last,
            p2p::bevy_systems::send_net_commands::<Payload>.in_set(p2p::MailboxIo::Send),
        );
        app.add_plugins(peers::TrackingPlugin);
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use super::NetPlugin;
    use crate::p2p;
    use crate::testing;
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut app = testing::TestApp::new().with_plugin(NetPlugin::<testing::DummyMessage>::new(
            vocabulary::GameId::from("test"),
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
                .get_resource::<Messages<vocabulary::NetCommand>>()
                .is_some()
        );
        assert!(
            app.world()
                .get_resource::<Messages<vocabulary::NetEvent>>()
                .is_some()
        );
        assert!(
            app.world()
                .get_resource::<vocabulary::LocalPeer>()
                .is_some()
        );
        assert!(app.world().get_resource::<p2p::ObservedAddr>().is_some());
        assert!(
            app.world()
                .get_resource::<vocabulary::EngineMailbox<testing::DummyMessage>>()
                .is_none()
        );
    }

    #[test]
    fn chosen_driver_starts_the_driver() {
        let started = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let mut app = testing::TestApp::new();
        app.insert_resource(vocabulary::ChosenDriver::<testing::DummyMessage>(Box::new(
            testing::CaptureDriver(started.clone()),
        )));
        app.add_plugins(NetPlugin::<testing::DummyMessage>::new(
            vocabulary::GameId::from("test"),
        ));
        app.update();
        assert!(started.load(std::sync::atomic::Ordering::SeqCst));
        assert!(
            app.world()
                .get_resource::<vocabulary::EngineMailbox<testing::DummyMessage>>()
                .is_some()
        );
    }
}

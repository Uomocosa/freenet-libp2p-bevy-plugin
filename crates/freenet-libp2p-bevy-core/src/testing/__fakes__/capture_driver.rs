use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use bevy::prelude::App;
use derive_more::Deref;

use crate::identity;
use crate::p2p;
use crate::testing;

#[derive(Clone, Deref)]
pub struct CaptureDriver(pub Arc<AtomicBool>);

impl<Payload: p2p::traits::Message> p2p::traits::SwarmDriver<Payload> for CaptureDriver {
    fn start(self: Box<Self>, _game: identity::GameId, app: &mut App) {
        self.store(true, std::sync::atomic::Ordering::SeqCst);
        app.insert_resource(p2p::Link::<Payload>(Box::new(testing::CaptureLink::<
            Payload,
        >::default())));
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    use super::CaptureDriver;
    use crate::identity;
    use crate::p2p;
    use crate::testing;

    #[test]
    fn test_usage() {
        let started = Arc::new(AtomicBool::new(false));
        let mut app = testing::TestApp::new();
        app.insert_resource(p2p::DriverOverride::<testing::DummyMessage>(Box::new(
            CaptureDriver(started.clone()),
        )));
        app.add_plugins(p2p::NetPlugin::<testing::DummyMessage>::new(
            identity::GameId::from("test"),
        ));
        app.update();
        assert!(started.load(Ordering::SeqCst));
        assert!(
            app.world()
                .get_resource::<p2p::Link<testing::DummyMessage>>()
                .is_some()
        );
    }
}

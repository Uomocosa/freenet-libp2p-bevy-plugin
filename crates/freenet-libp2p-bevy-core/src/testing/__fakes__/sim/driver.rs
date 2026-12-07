use bevy::prelude::App;
use derive_more::Deref;

use crate::identity;
use crate::p2p;
use crate::testing;

#[derive(Deref)]
pub struct Driver<Payload: p2p::traits::Message>(pub testing::EndpointSlot<Payload>);

impl<Payload: p2p::traits::Message> p2p::traits::SwarmDriver<Payload> for Driver<Payload> {
    fn start(self: Box<Self>, game: identity::GameId, app: &mut App) {
        let link = testing::sim::Link::<Payload>::default();
        app.insert_resource(p2p::Link::<Payload>(Box::new(link.clone())));
        if let Ok(mut slot) = self.lock() {
            *slot = Some(testing::sim::Endpoint { link, game });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Driver;
    use crate::identity;
    use crate::p2p;
    use crate::testing;

    #[test]
    fn test_usage() {
        let slot = testing::EndpointSlot::<testing::DummyMessage>::default();
        let mut app = testing::TestApp::new();
        app.insert_resource(p2p::DriverOverride::<testing::DummyMessage>(Box::new(
            Driver(slot.clone()),
        )));
        app.add_plugins(p2p::NetPlugin::<testing::DummyMessage>::new(
            identity::GameId::from("test"),
        ));
        app.update();
        assert!(slot.take_endpoint().is_some());
    }
}

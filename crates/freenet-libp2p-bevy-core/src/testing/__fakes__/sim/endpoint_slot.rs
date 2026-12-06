use std::sync::{Arc, Mutex};

use derive_more::Deref;

use crate::p2p;
use crate::testing;

#[derive(Deref, Clone)]
pub struct EndpointSlot<Payload: p2p::traits::Message>(
    pub Arc<Mutex<Option<testing::sim::Endpoint<Payload>>>>,
);

impl<Payload: p2p::traits::Message> Default for EndpointSlot<Payload> {
    fn default() -> Self {
        Self(Arc::new(Mutex::new(None)))
    }
}

impl<Payload: p2p::traits::Message> EndpointSlot<Payload> {
    #[must_use]
    pub fn take_endpoint(&self) -> Option<testing::sim::Endpoint<Payload>> {
        let mut endpoint = self.lock().ok()?;
        endpoint.take()
    }
}

#[cfg(test)]
mod tests {
    use super::EndpointSlot;
    use crate::identity;
    use crate::testing;

    #[test]
    fn test_usage() {
        let slot = EndpointSlot::<testing::DummyMessage>::default();
        assert!(slot.take_endpoint().is_none());
        *slot.lock().unwrap() = Some(testing::sim::Endpoint {
            link: testing::sim::Link::default(),
            game: identity::GameId::from("game"),
        });
        let endpoint = slot.take_endpoint().expect("endpoint");
        assert_eq!(endpoint.game, identity::GameId::from("game"));
    }
}

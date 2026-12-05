use std::sync::{Arc, Mutex};

use derive_more::Deref;

use crate::p2p;

#[derive(Deref, Clone)]
pub struct EndpointSlot<Payload: p2p::traits::Message>(
    pub Arc<Mutex<Option<p2p::DriverEnds<Payload>>>>,
);

impl<Payload: p2p::traits::Message> Default for EndpointSlot<Payload> {
    fn default() -> Self {
        Self(Arc::new(Mutex::new(None)))
    }
}

impl<Payload: p2p::traits::Message> EndpointSlot<Payload> {
    #[must_use]
    pub fn take_ends(&self) -> Option<p2p::DriverEnds<Payload>> {
        let mut ends = self.lock().ok()?;
        ends.take()
    }
}

#[cfg(test)]
mod tests {
    use super::EndpointSlot;
    use crate::identity;
    use crate::p2p;
    use crate::testing;

    #[test]
    fn test_usage() {
        let slot = EndpointSlot::<testing::DummyMessage>::default();
        assert!(slot.take_ends().is_none());
        let (_commands, command_rx) = tokio::sync::mpsc::unbounded_channel();
        let (_libp2p_commands, libp2p_rx) = tokio::sync::mpsc::unbounded_channel();
        let (events, _events_rx) = tokio::sync::mpsc::unbounded_channel();
        *slot.lock().unwrap() = Some(p2p::DriverEnds {
            commands: command_rx,
            libp2p_commands: libp2p_rx,
            events,
            game: identity::GameId::from("game"),
        });
        let ends = slot.take_ends().expect("ends");
        assert_eq!(ends.game, identity::GameId::from("game"));
    }
}

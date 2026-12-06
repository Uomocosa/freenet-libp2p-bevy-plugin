use std::sync::{Arc, Mutex};

use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

use crate::p2p;
use crate::testing;

#[derive(Clone, Deref)]
pub struct Link<Payload: p2p::traits::Message>(pub Arc<Mutex<testing::sim::LinkEnds<Payload>>>);

impl<Payload: p2p::traits::Message> Default for Link<Payload> {
    fn default() -> Self {
        Self(Arc::new(Mutex::new(testing::sim::LinkEnds {
            outbox: Vec::new(),
            inbox: Vec::new(),
        })))
    }
}

#[atomic_delegates]
impl<Payload: p2p::traits::Message> p2p::traits::Link<Payload> for Link<Payload> {
    fn send(&mut self, command: p2p::Command<Payload>) {}
    fn drain(&mut self) -> Vec<p2p::Event<Payload>> {}
}

#[atomic_delegates]
impl<Payload: p2p::traits::Message> Link<Payload> {
    pub fn take_outbox(&mut self) -> Vec<p2p::Command<Payload>> {}
}

impl<Payload: p2p::traits::Message> Link<Payload> {
    pub fn push_inbox(&mut self, events: impl IntoIterator<Item = p2p::Event<Payload>>) {
        if let Ok(mut ends) = self.lock() {
            ends.inbox.extend(events);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::p2p;
    use crate::p2p::traits::Link;
    use crate::testing;

    #[test]
    fn test_usage() {
        let mut link = testing::sim::Link::<()>::default();
        link.send(p2p::Command::Net(p2p::Libp2pCommand::MeasureHistoryStore));
        let outbox = link.take_outbox();
        assert_eq!(outbox.len(), 1);
        assert!(link.take_outbox().is_empty());

        link.push_inbox([p2p::Event::Error("boom".to_string())]);
        let drained = link.drain();
        assert_eq!(drained.len(), 1);
        assert!(link.drain().is_empty());
    }
}

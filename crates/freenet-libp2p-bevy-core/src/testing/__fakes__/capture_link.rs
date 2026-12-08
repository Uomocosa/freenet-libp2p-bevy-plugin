use std::sync::{Arc, Mutex};

use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

use crate::p2p;

type Mailbox<Payload> = (Vec<p2p::Command<Payload>>, Vec<p2p::Event<Payload>>);

#[derive(Clone, Deref)]
pub struct CaptureLink<Payload: p2p::traits::Message>(pub Arc<Mutex<Mailbox<Payload>>>);

impl<Payload: p2p::traits::Message> Default for CaptureLink<Payload> {
    fn default() -> Self {
        Self(Arc::new(Mutex::new((Vec::new(), Vec::new()))))
    }
}

#[atomic_delegates]
impl<Payload: p2p::traits::Message> p2p::traits::Link<Payload> for CaptureLink<Payload> {
    fn send(&mut self, command: p2p::Command<Payload>) {}
    fn drain(&mut self) -> Vec<p2p::Event<Payload>> {}
}

#[atomic_delegates]
impl<Payload: p2p::traits::Message> CaptureLink<Payload> {
    pub fn take_outbox(&mut self) -> Vec<p2p::Command<Payload>> {}
    pub fn push_inbox(&mut self, events: impl IntoIterator<Item = p2p::Event<Payload>>) {}
}

#[cfg(test)]
mod tests {
    use crate::p2p;
    use crate::p2p::traits::Link;
    use crate::testing;

    #[test]
    fn test_usage() {
        let mut link = testing::CaptureLink::<()>::default();
        link.send(p2p::Command::Net(p2p::NetCommand::MeasureHistoryStore));
        let outbox = link.take_outbox();
        assert_eq!(outbox.len(), 1);
        assert!(link.take_outbox().is_empty());

        link.push_inbox([p2p::Event::Error("boom".to_string())]);
        let drained = link.drain();
        assert_eq!(drained.len(), 1);
        assert!(link.drain().is_empty());
    }
}

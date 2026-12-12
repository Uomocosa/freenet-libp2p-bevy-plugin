use std::sync::{Arc, Mutex};

use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

use vocabulary;

type Mailbox<Payload> = (
    Vec<vocabulary::Outgoing<Payload>>,
    Vec<vocabulary::Incoming<Payload>>,
);

#[derive(Clone, Deref)]
pub struct CaptureMailbox<Payload: vocabulary::GamePayload>(pub Arc<Mutex<Mailbox<Payload>>>);

impl<Payload: vocabulary::GamePayload> Default for CaptureMailbox<Payload> {
    fn default() -> Self {
        Self(Arc::new(Mutex::new((Vec::new(), Vec::new()))))
    }
}

#[atomic_delegates]
impl<Payload: vocabulary::GamePayload> vocabulary::Mailbox<Payload> for CaptureMailbox<Payload> {
    fn send(&mut self, command: vocabulary::Outgoing<Payload>) {}
    fn drain(&mut self) -> Vec<vocabulary::Incoming<Payload>> {}
}

#[atomic_delegates]
impl<Payload: vocabulary::GamePayload> CaptureMailbox<Payload> {
    pub fn take_outbox(&mut self) -> Vec<vocabulary::Outgoing<Payload>> {}
    pub fn push_inbox(&mut self, events: impl IntoIterator<Item = vocabulary::Incoming<Payload>>) {}
}

#[cfg(test)]
mod tests {
    use crate::p2p;
    use crate::testing;
    use vocabulary::Mailbox;

    #[test]
    fn test_usage() {
        let mut mailbox = testing::CaptureMailbox::<()>::default();
        mailbox.send(vocabulary::Outgoing::Net(
            p2p::NetCommand::MeasureHistoryStore,
        ));
        let outbox = mailbox.take_outbox();
        assert_eq!(outbox.len(), 1);
        assert!(mailbox.take_outbox().is_empty());

        mailbox.push_inbox([vocabulary::Incoming::Error("boom".to_string())]);
        let drained = mailbox.drain();
        assert_eq!(drained.len(), 1);
        assert!(mailbox.drain().is_empty());
    }
}

use std::sync::Mutex;

use atomic_delegate_macros::atomic_delegates;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

pub struct TokioMailbox<Payload: vocabulary::GamePayload> {
    pub commands: UnboundedSender<vocabulary::Outgoing<Payload>>,
    pub events: Mutex<Option<UnboundedReceiver<vocabulary::Incoming<Payload>>>>,
}

#[atomic_delegates]
impl<Payload: vocabulary::GamePayload> vocabulary::Mailbox<Payload> for TokioMailbox<Payload> {
    fn send(&mut self, command: vocabulary::Outgoing<Payload>) {}
    fn drain(&mut self) -> Vec<vocabulary::Incoming<Payload>> {}
}

#[cfg(test)]
mod tests {
    use leyline_protocols::p2p;
    use vocabulary::Mailbox;

    use super::TokioMailbox;

    #[test]
    fn test_usage() {
        let (commands, mut received) = tokio::sync::mpsc::unbounded_channel();
        let (sent, events) = tokio::sync::mpsc::unbounded_channel();
        let mut mailbox = TokioMailbox::<()> {
            commands,
            events: std::sync::Mutex::new(Some(events)),
        };
        mailbox.send(vocabulary::Outgoing::Net(
            p2p::NetCommand::MeasureHistoryStore,
        ));
        assert!(received.try_recv().is_ok());
        sent.send(vocabulary::Incoming::Error("boom".to_string()))
            .ok();
        assert_eq!(mailbox.drain().len(), 1);
    }
}

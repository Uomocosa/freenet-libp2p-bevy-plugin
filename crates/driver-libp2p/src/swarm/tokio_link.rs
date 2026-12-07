use std::sync::Mutex;

use atomic_delegate_macros::atomic_delegates;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use freenet_libp2p_bevy_core::p2p;

pub struct TokioLink<Payload: p2p::traits::Message> {
    pub commands: UnboundedSender<p2p::Command<Payload>>,
    pub events: Mutex<Option<UnboundedReceiver<p2p::Event<Payload>>>>,
}

#[atomic_delegates]
impl<Payload: p2p::traits::Message> p2p::traits::Link<Payload> for TokioLink<Payload> {
    fn send(&mut self, command: p2p::Command<Payload>) {}
    fn drain(&mut self) -> Vec<p2p::Event<Payload>> {}
}

#[cfg(test)]
mod tests {
    use freenet_libp2p_bevy_core::p2p;
    use freenet_libp2p_bevy_core::p2p::traits::Link;

    use super::TokioLink;

    #[test]
    fn test_usage() {
        let (commands, mut received) = tokio::sync::mpsc::unbounded_channel();
        let (sent, events) = tokio::sync::mpsc::unbounded_channel();
        let mut link = TokioLink::<()> {
            commands,
            events: std::sync::Mutex::new(Some(events)),
        };
        link.send(p2p::Command::Net(p2p::NetCommand::MeasureHistoryStore));
        assert!(received.try_recv().is_ok());
        sent.send(p2p::Event::Error("boom".to_string())).ok();
        assert_eq!(link.drain().len(), 1);
    }
}

use crate::p2p;

pub trait Link<Payload: p2p::traits::Message>: Send + Sync + 'static {
    fn send(&mut self, command: p2p::Command<Payload>);
    fn drain(&mut self) -> Vec<p2p::Event<Payload>>;
}

#[cfg(test)]
mod tests {
    use crate::p2p;

    #[test]
    fn test_usage() {
        use super::Link;

        struct DummyLink {
            sent: Vec<p2p::Command<()>>,
            inbox: Vec<p2p::Event<()>>,
        }

        impl Link<()> for DummyLink {
            fn send(&mut self, command: p2p::Command<()>) {
                self.sent.push(command);
            }

            fn drain(&mut self) -> Vec<p2p::Event<()>> {
                std::mem::take(&mut self.inbox)
            }
        }

        let mut link = DummyLink {
            sent: Vec::new(),
            inbox: vec![p2p::Event::Error("boom".to_string())],
        };
        link.send(p2p::Command::Net(p2p::Libp2pCommand::MeasureHistoryStore));
        assert_eq!(link.sent.len(), 1);
        assert_eq!(link.drain().len(), 1);
    }
}

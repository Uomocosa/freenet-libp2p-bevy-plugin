use crate::{GamePayload, Incoming, Outgoing};

/// The engine's two-way mailbox to the network.
///
/// Each frame the engine posts `Outgoing` items with `send` and collects the
/// `Incoming` items that arrived since the last frame with `drain`. The engine
/// never touches sockets: a `NetworkDriver` owns the network and installs an
/// implementation (libp2p swarm behind tokio channels in production, an in-memory
/// capture in tests) as the `EngineMailbox` resource.
pub trait Mailbox<Payload: GamePayload>: Send + Sync + 'static {
    fn send(&mut self, outgoing: Outgoing<Payload>);
    fn drain(&mut self) -> Vec<Incoming<Payload>>;
}

#[cfg(test)]
mod tests {
    use crate::{Incoming, NetCommand, Outgoing};

    use super::Mailbox;

    #[test]
    fn test_usage() {
        struct DummyMailbox {
            sent: Vec<Outgoing<()>>,
            inbox: Vec<Incoming<()>>,
        }

        impl Mailbox<()> for DummyMailbox {
            fn send(&mut self, outgoing: Outgoing<()>) {
                self.sent.push(outgoing);
            }

            fn drain(&mut self) -> Vec<Incoming<()>> {
                std::mem::take(&mut self.inbox)
            }
        }

        let mut mailbox = DummyMailbox {
            sent: Vec::new(),
            inbox: vec![Incoming::Error("boom".to_string())],
        };
        mailbox.send(Outgoing::Net(NetCommand::MeasureHistoryStore));
        assert_eq!(mailbox.sent.len(), 1);
        assert_eq!(mailbox.drain().len(), 1);
    }
}

use std::sync::Mutex;

use bevy::prelude::App;

use crate::identity;
use crate::p2p;

pub struct Libp2pDriver {
    pub config: p2p::RunnerConfig,
    pub keypair: libp2p::identity::Keypair,
}

impl<Payload: p2p::traits::Message> p2p::traits::SwarmDriver<Payload> for Libp2pDriver {
    fn start(self: Box<Self>, _game: identity::GameId, app: &mut App) {
        let Self { config, keypair } = *self;
        let ((commands, command_rx), (event_tx, event_rx)) = (
            tokio::sync::mpsc::unbounded_channel::<p2p::Command<Payload>>(),
            tokio::sync::mpsc::unbounded_channel::<p2p::Event<Payload>>(),
        );
        let _ = (
            app.insert_resource(p2p::Link::<Payload>(Box::new(p2p::TokioLink {
                commands,
                events: Mutex::new(Some(event_rx)),
            }))),
            config.spawn_runner::<Payload>(command_rx, event_tx, keypair),
        );
    }
}

#[cfg(test)]
mod tests {
    use crate::identity;
    use crate::p2p;

    #[test]
    fn test_usage() {
        let driver = p2p::Libp2pDriver {
            config: p2p::RunnerConfig {
                mode: p2p::TransportMode::Both,
                mdns: p2p::MdnsMode::Disabled,
                game: identity::GameId::from("test"),
                gossipsub: p2p::GossipsubConfig::default(),
            },
            keypair: libp2p::identity::Keypair::generate_ed25519(),
        };
        assert_eq!(driver.config.game.as_str(), "test");
    }
}

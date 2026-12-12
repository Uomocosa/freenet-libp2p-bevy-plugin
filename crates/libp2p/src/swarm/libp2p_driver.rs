use std::sync::Mutex;

use bevy::prelude::World;

use crate::swarm;
#[cfg(feature = "testing")]
use crate::testing;
use vocabulary;

pub struct Libp2pDriver {
    pub config: swarm::RunnerConfig,
    pub keypair: libp2p::identity::Keypair,
}

impl<Payload: vocabulary::GamePayload> vocabulary::NetworkDriver<Payload> for Libp2pDriver {
    fn start(self: Box<Self>, _game: vocabulary::GameId, world: &mut World) {
        let Self { config, keypair } = *self;
        let ((commands, command_rx), (event_tx, event_rx)) = (
            tokio::sync::mpsc::unbounded_channel::<vocabulary::Outgoing<Payload>>(),
            tokio::sync::mpsc::unbounded_channel::<vocabulary::Incoming<Payload>>(),
        );
        {
            #[cfg(feature = "testing")]
            let (test_commands_tx, test_commands_rx) = tokio::sync::mpsc::unbounded_channel();
            #[cfg(feature = "testing")]
            world.insert_resource(testing::TestControl::new(test_commands_tx));
            world.insert_resource(vocabulary::EngineMailbox::<Payload>(Box::new(
                swarm::TokioMailbox {
                    commands,
                    events: Mutex::new(Some(event_rx)),
                },
            )));
            #[cfg(not(feature = "testing"))]
            drop(config.spawn_runner::<Payload>(command_rx, event_tx, keypair));
            #[cfg(feature = "testing")]
            drop(config.spawn_runner::<Payload>(
                command_rx,
                event_tx,
                keypair,
                Some(test_commands_rx),
            ));
        }
    }
}

#[cfg(test)]
mod tests {

    use leyline_protocols::testing;
    use vocabulary;

    use crate::plugin;
    use crate::swarm;

    #[test]
    fn implements_the_engine_network_driver() {
        fn assert_driver<Driver: vocabulary::NetworkDriver<testing::DummyMessage>>() {}
        assert_driver::<swarm::Libp2pDriver>();
    }

    #[test]
    fn test_usage() {
        let driver = swarm::Libp2pDriver {
            config: swarm::RunnerConfig {
                mode: plugin::TransportMode::Both,
                mdns: plugin::MdnsMode::Disabled,
                game: vocabulary::GameId::from("test"),
                gossipsub: plugin::GossipsubConfig::default(),
                ready_debounce: std::time::Duration::from_millis(250),
            },
            keypair: libp2p::identity::Keypair::generate_ed25519(),
        };
        assert_eq!(driver.config.game.as_str(), "test");
    }
}

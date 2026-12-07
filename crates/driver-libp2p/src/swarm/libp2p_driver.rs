use std::sync::Mutex;

use bevy::prelude::App;

use crate::swarm;
#[cfg(feature = "testing")]
use crate::testing;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;

pub struct Libp2pDriver {
    pub config: swarm::RunnerConfig,
    pub keypair: libp2p::identity::Keypair,
}

impl<Payload: p2p::traits::Message> p2p::traits::SwarmDriver<Payload> for Libp2pDriver {
    fn start(self: Box<Self>, _game: identity::GameId, app: &mut App) {
        let Self { config, keypair } = *self;
        let ((commands, command_rx), (event_tx, event_rx)) = (
            tokio::sync::mpsc::unbounded_channel::<p2p::Command<Payload>>(),
            tokio::sync::mpsc::unbounded_channel::<p2p::Event<Payload>>(),
        );
        {
            #[cfg(feature = "testing")]
            let (test_commands_tx, test_commands_rx) = tokio::sync::mpsc::unbounded_channel();
            #[cfg(feature = "testing")]
            app.insert_resource(testing::TestControl::new(test_commands_tx));
            app.insert_resource(p2p::Link::<Payload>(Box::new(swarm::TokioLink {
                commands,
                events: Mutex::new(Some(event_rx)),
            })));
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
    use freenet_libp2p_bevy_core::identity;
    use freenet_libp2p_bevy_core::p2p;
    use freenet_libp2p_bevy_core::testing;

    use crate::plugin;
    use crate::swarm;

    #[test]
    fn implements_the_engine_swarm_driver() {
        fn assert_driver<Driver: p2p::traits::SwarmDriver<testing::DummyMessage>>() {}
        assert_driver::<swarm::Libp2pDriver>();
    }

    #[test]
    fn test_usage() {
        let driver = swarm::Libp2pDriver {
            config: swarm::RunnerConfig {
                mode: plugin::TransportMode::Both,
                mdns: plugin::MdnsMode::Disabled,
                game: identity::GameId::from("test"),
                gossipsub: plugin::GossipsubConfig::default(),
                ready_debounce: std::time::Duration::from_millis(250),
            },
            keypair: libp2p::identity::Keypair::generate_ed25519(),
        };
        assert_eq!(driver.config.game.as_str(), "test");
    }
}

use bevy::prelude::App;

use crate::p2p;

pub struct Libp2pDriver {
    pub config: p2p::RunnerConfig,
    pub keypair: libp2p::identity::Keypair,
}

impl<Payload: p2p::traits::Message> p2p::traits::SwarmDriver<Payload> for Libp2pDriver {
    fn start(self: Box<Self>, ends: p2p::DriverEnds<Payload>, _app: &mut App) {
        let Self { config, keypair } = *self;
        let _runner = config.spawn_runner::<Payload>(
            ends.commands,
            ends.libp2p_commands,
            ends.events,
            keypair,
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

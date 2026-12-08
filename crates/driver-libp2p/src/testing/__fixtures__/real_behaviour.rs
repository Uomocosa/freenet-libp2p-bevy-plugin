use libp2p::identity::Keypair;

use crate::plugin;
use crate::swarm;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;

pub fn real_behaviour<Payload: p2p::traits::Message>(
    keypair: &Keypair,
) -> Result<swarm::Behaviour<Payload>, Box<dyn std::error::Error + Send + Sync>> {
    let config = swarm::RunnerConfig {
        mode: plugin::TransportMode::Both,
        mdns: plugin::MdnsMode::Disabled,
        game: identity::GameId::from("test"),
        gossipsub: plugin::GossipsubConfig::default(),
        ready_debounce: std::time::Duration::from_millis(250),
    };
    let (transport, relay_client) = libp2p::relay::client::new(keypair.public().to_peer_id());
    std::mem::forget(transport);
    config.behaviour(keypair, relay_client)
}

#[cfg(test)]
mod tests {
    use freenet_libp2p_bevy_core::testing as core_testing;
    use libp2p::identity::Keypair;

    use super::real_behaviour;

    #[test]
    fn test_usage() {
        let keypair = Keypair::generate_ed25519();
        let behaviour = real_behaviour::<core_testing::DummyMessage>(&keypair);
        assert!(behaviour.is_ok());
    }
}

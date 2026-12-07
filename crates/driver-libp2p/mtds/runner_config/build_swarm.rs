#[cfg(feature = "testing")]
use libp2p::core::transport::Transport as _;
use libp2p::identity::Keypair;
use libp2p::{noise, tcp, yamux};

#[cfg(feature = "testing")]
use crate::plugin;
use crate::swarm;
use freenet_libp2p_bevy_core::p2p;

pub fn build_swarm<Payload: p2p::traits::Message>(
    config: &swarm::RunnerConfig,
    keypair: Keypair,
) -> Result<libp2p::Swarm<swarm::Behaviour<Payload>>, String> {
    let builder = libp2p::SwarmBuilder::with_existing_identity(keypair).with_tokio();
    let swarm = match config.mode {
        #[cfg(feature = "testing")]
        plugin::TransportMode::Memory => builder
            .with_other_transport(
                |kp| -> Result<_, Box<dyn std::error::Error + Send + Sync>> {
                    let noise_config = noise::Config::new(kp)?;
                    Ok(libp2p::core::transport::MemoryTransport::default()
                        .upgrade(libp2p::core::upgrade::Version::V1)
                        .authenticate(noise_config)
                        .multiplex(yamux::Config::default()))
                },
            )
            .map_err(|e| e.to_string())?
            .with_relay_client(noise::Config::new, yamux::Config::default)
            .map_err(|e| e.to_string())?
            .with_behaviour(|kp, relay| config.behaviour(kp, relay))
            .map_err(|e| e.to_string())?
            .with_swarm_config(|cfg| {
                cfg.with_idle_connection_timeout(std::time::Duration::from_secs(u64::MAX))
            })
            .build(),
        _ => builder
            .with_tcp(
                tcp::Config::default(),
                noise::Config::new,
                yamux::Config::default,
            )
            .map_err(|e| e.to_string())?
            .with_quic()
            .with_dns()
            .map_err(|e| e.to_string())?
            .with_relay_client(noise::Config::new, yamux::Config::default)
            .map_err(|e| e.to_string())?
            .with_behaviour(|kp, relay| config.behaviour(kp, relay))
            .map_err(|e| e.to_string())?
            .with_swarm_config(|cfg| {
                cfg.with_idle_connection_timeout(std::time::Duration::from_secs(u64::MAX))
            })
            .build(),
    };
    Ok(swarm)
}

#[cfg(test)]
mod tests {
    use libp2p::identity::Keypair;

    use super::build_swarm;
    use freenet_libp2p_bevy_core::identity;

    use crate::plugin;
    use crate::swarm;
    use freenet_libp2p_bevy_core::testing as core_testing;

    #[test]
    fn test_usage() {
        let kp = Keypair::generate_ed25519();
        let config = swarm::RunnerConfig {
            mode: plugin::TransportMode::Both,
            mdns: plugin::MdnsMode::Disabled,
            game: identity::GameId::from("test"),
            gossipsub: plugin::GossipsubConfig::default(),
            ready_debounce: std::time::Duration::from_millis(250),
        };
        let swarm = build_swarm::<core_testing::DummyMessage>(&config, kp);
        assert!(swarm.is_ok());
    }
}

use libp2p::identity::Keypair;
use libp2p::kad::store::{MemoryStore, MemoryStoreConfig};
use libp2p::{
    StreamProtocol, dcutr, gossipsub, identify, kad, noise, ping, relay, request_response, tcp,
    yamux,
};

use crate::swarm;
use crate::swarm::traits::SyncProtocol;
use freenet_libp2p_bevy_core::p2p;

pub fn build_swarm<Payload: p2p::traits::Message>(
    config: &swarm::RunnerConfig,
    keypair: Keypair,
) -> Result<libp2p::Swarm<swarm::Behaviour<Payload>>, String> {
    let peer_id = keypair.public().to_peer_id();
    let swarm = libp2p::SwarmBuilder::with_existing_identity(keypair)
        .with_tokio()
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
        .with_behaviour(
            |kp,
             relay_client|
             -> Result<swarm::Behaviour<Payload>, Box<dyn std::error::Error + Send + Sync>> {
                let mut kad_cfg = kad::Config::default();
                let Some(replication) = std::num::NonZeroUsize::new(8) else {
                    return Err("invalid replication factor".into());
                };
                kad_cfg.set_replication_factor(replication);
                kad_cfg.set_max_packet_size(p2p::KADEMLIA_MAX_PACKET_BYTES);
                let store = MemoryStore::with_config(
                    kp.public().to_peer_id(),
                    MemoryStoreConfig {
                        max_records: p2p::KADEMLIA_MAX_RECORDS,
                        ..MemoryStoreConfig::default()
                    },
                );
                let mut kademlia = kad::Behaviour::with_config(peer_id, store, kad_cfg);
                kademlia.set_mode(Some(kad::Mode::Server));
                let rr = request_response::Behaviour::with_codec(
                    swarm::MessageCodec::<Payload>::default(),
                    [(
                        StreamProtocol::new("/global/1.0.0"),
                        request_response::ProtocolSupport::Full,
                    )],
                    request_response::Config::default(),
                );
                let peer_exchange = request_response::Behaviour::with_codec(
                    swarm::MessageCodec::<Vec<u8>>::default(),
                    [(
                        StreamProtocol::new("/global/pex/1.0.0"),
                        request_response::ProtocolSupport::Full,
                    )],
                    request_response::Config::default(),
                );
                let replica_sync = request_response::Behaviour::with_codec(
                    swarm::MessageCodec::<swarm::ReplicaWireRequest, swarm::ReplicaWireResponse>::default(),
                    [(
                        config.game.sync_protocol().map_err(|error| format!("zone sync: {error}"))?,
                        request_response::ProtocolSupport::Full,
                    )],
                    request_response::Config::default(),
                );
                let gossipsub = gossipsub::Behaviour::new(
                    gossipsub::MessageAuthenticity::Signed(kp.clone()),
                    config.gossipsub
                        .config()
                        .map_err(|e| format!("gossipsub: {e}"))?,
                )
                .map_err(|e| format!("gossipsub: {e}"))?;
                Ok(swarm::Behaviour {
                    request_response: rr,
                    peer_exchange,
                    replica_sync,
                    kademlia,
                    identify: identify::Behaviour::new(identify::Config::new(
                        "/global/id/1.0.0".to_string(),
                        kp.public(),
                    )),
                    ping: ping::Behaviour::default(),
                    gossipsub,
                    relay: relay::Behaviour::new(peer_id, relay::Config::default()),
                    relay_client,
                    dcutr: dcutr::Behaviour::new(peer_id),
                    mdns: config.mdns.mdns_behaviour(peer_id),
                })
            },
        )
        .map_err(|e| e.to_string())?
        .with_swarm_config(|cfg| {
            cfg.with_idle_connection_timeout(std::time::Duration::from_secs(u64::MAX))
        })
        .build();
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
        };
        let swarm = build_swarm::<core_testing::DummyMessage>(&config, kp);
        assert!(swarm.is_ok());
    }
}

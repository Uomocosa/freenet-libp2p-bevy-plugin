use libp2p::kad::store::{MemoryStore, MemoryStoreConfig};
use libp2p::{StreamProtocol, dcutr, gossipsub, identify, kad, ping, relay, request_response};

use crate::swarm;
use crate::swarm::traits::SyncProtocol;
use freenet_libp2p_bevy_core::p2p;

pub fn behaviour<Payload: p2p::traits::Message>(
    config: &swarm::RunnerConfig,
    kp: &libp2p::identity::Keypair,
    relay_client: relay::client::Behaviour,
) -> Result<swarm::Behaviour<Payload>, Box<dyn std::error::Error + Send + Sync>> {
    let peer_id = kp.public().to_peer_id();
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
            config
                .game
                .sync_protocol()
                .map_err(|error| format!("zone sync: {error}"))?,
            request_response::ProtocolSupport::Full,
        )],
        request_response::Config::default(),
    );
    let gossipsub = gossipsub::Behaviour::new(
        gossipsub::MessageAuthenticity::Signed(kp.clone()),
        config
            .gossipsub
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
        block_list: libp2p::allow_block_list::Behaviour::default(),
    })
}

#[cfg(test)]
mod tests {
    use libp2p::identity::Keypair;

    use super::behaviour;
    use crate::plugin;
    use crate::swarm;
    use freenet_libp2p_bevy_core::identity;
    use freenet_libp2p_bevy_core::testing as core_testing;

    #[test]
    fn test_usage() {
        let keypair = Keypair::generate_ed25519();
        let config = swarm::RunnerConfig {
            mode: plugin::TransportMode::Both,
            mdns: plugin::MdnsMode::Disabled,
            game: identity::GameId::from("test"),
            gossipsub: plugin::GossipsubConfig::default(),
            ready_debounce: std::time::Duration::from_millis(250),
        };
        let (_transport, relay) = libp2p::relay::client::new(keypair.public().to_peer_id());
        let behaviour = behaviour::<core_testing::DummyMessage>(&config, &keypair, relay);
        assert!(behaviour.is_ok());
    }
}

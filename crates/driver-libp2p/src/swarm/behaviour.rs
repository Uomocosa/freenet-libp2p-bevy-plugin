#![allow(unreachable_code)]

use libp2p::kad::store::MemoryStore;
use libp2p::swarm::NetworkBehaviour;
use libp2p::swarm::behaviour::toggle::Toggle;
use libp2p::{dcutr, gossipsub, identify, kad, mdns, ping, relay, request_response};

use crate::swarm;
use freenet_libp2p_bevy_core::p2p;

#[derive(NetworkBehaviour)]
pub struct Behaviour<Payload: p2p::traits::Message> {
    pub request_response: request_response::Behaviour<swarm::MessageCodec<Payload>>,
    pub peer_exchange: request_response::Behaviour<swarm::MessageCodec<Vec<u8>>>,
    pub replica_sync: request_response::Behaviour<
        swarm::MessageCodec<swarm::ReplicaWireRequest, swarm::ReplicaWireResponse>,
    >,
    pub kademlia: kad::Behaviour<MemoryStore>,
    pub identify: identify::Behaviour,
    pub ping: ping::Behaviour,
    pub gossipsub: gossipsub::Behaviour,
    pub relay: relay::Behaviour,
    pub relay_client: relay::client::Behaviour,
    pub dcutr: dcutr::Behaviour,
    pub mdns: Toggle<mdns::tokio::Behaviour>,
    pub block_list: libp2p::allow_block_list::Behaviour<libp2p::allow_block_list::BlockedPeers>,
}

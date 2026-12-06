use bevy::prelude::{Reflect, SystemSet};
use serde::{Deserialize, Serialize};

use crate::identity;
use crate::p2p;
use crate::replica_sync;

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum P2PSet {
    Poll,
    Send,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChunkError {
    WrongChunkCount { expected: u32, actual: usize },
    HashMismatch,
    Codec(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SnapshotRequest {
    Fetch {
        zone: identity::ZoneName,
        part: u32,
    },
    FetchReplicaSlice {
        zone: identity::ZoneName,
        index: replica_sync::ReplicaSliceIndex,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SnapshotResponse {
    Part {
        zone: identity::ZoneName,
        part: u32,
        total: u32,
        data: Vec<u8>,
    },
    Missing {
        zone: identity::ZoneName,
    },
    ReplicaSlice {
        zone: identity::ZoneName,
        index: replica_sync::ReplicaSliceIndex,
        data: Vec<u8>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Command<Payload> {
    Net(p2p::Libp2pCommand),
    Send {
        peer_id: identity::PeerId,
        payload: Payload,
    },
    PublishInJoinedZone {
        payload: Payload,
    },
    PublishToSpecificZone {
        zone: identity::ZoneName,
        payload: Payload,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Event<Payload> {
    Libp2p(p2p::Libp2pEvent),
    Message {
        from: identity::PeerId,
        payload: Payload,
    },
    ZoneMessage {
        zone: identity::ZoneName,
        from: identity::PeerId,
        payload: Payload,
    },
    Error(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Reflect)]
pub enum PeerConnectionStatus {
    Connected,
    NotConnected,
}

use bevy::prelude::{Reflect, SystemSet};
use serde::{Deserialize, Serialize};

use crate::p2p;
use crate::replica_sync;
use vocabulary;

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
pub enum ReplicaRequest {
    Replica {
        zone: vocabulary::ZoneName,
    },
    Slice {
        zone: vocabulary::ZoneName,
        index: replica_sync::ReplicaSliceIndex,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Command<Payload> {
    Net(p2p::NetCommand),
    Send {
        peer_id: vocabulary::PeerId,
        payload: Payload,
    },
    PublishInJoinedZone {
        payload: Payload,
    },
    PublishToSpecificZone {
        zone: vocabulary::ZoneName,
        payload: Payload,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Event<Payload> {
    Net(p2p::NetEvent),
    Message {
        from: vocabulary::PeerId,
        payload: Payload,
    },
    ZoneMessage {
        zone: vocabulary::ZoneName,
        from: vocabulary::PeerId,
        payload: Payload,
    },
    Error(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Held {
    First,
    Again { holds: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Released {
    Last,
    StillHeld { holds: u32 },
    NotHeld,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZoneHolder {
    Member,
    Spectator,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Reflect)]
pub enum PeerConnectionStatus {
    Connected,
    NotConnected,
}

use bevy::prelude::{Reflect, SystemSet};
use serde::{Deserialize, Serialize};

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

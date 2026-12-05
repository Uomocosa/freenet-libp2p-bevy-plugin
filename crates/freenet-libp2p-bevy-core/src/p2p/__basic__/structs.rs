use serde::{Deserialize, Serialize};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use crate::identity;
use crate::p2p;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryChunkId {
    pub prefix: p2p::HistoryKeyPrefix,
    pub content_hash: p2p::ContentHash,
    pub chunk: p2p::ChunkIndex,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryManifest {
    pub lamport_max: u64,
    pub chunk_count: u32,
    pub content_hash: p2p::ContentHash,
}

pub struct DriverEnds<Payload: p2p::traits::Message> {
    pub commands: UnboundedReceiver<p2p::Command<Payload>>,
    pub libp2p_commands: UnboundedReceiver<p2p::Libp2pCommand>,
    pub events: UnboundedSender<p2p::Event<Payload>>,
    pub game: identity::GameId,
}

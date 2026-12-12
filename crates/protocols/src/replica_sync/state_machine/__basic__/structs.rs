use std::collections::BTreeMap;

use crate::p2p;
use crate::replica_sync;
use vocabulary;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SliceAntiEntropyState {
    pub fetches_awaiting_reply: BTreeMap<
        vocabulary::PeerId,
        BTreeMap<vocabulary::ReplicaSliceIndex, replica_sync::ElapsedSinceAppStart>,
    >,
    pub max_fetches_per_peer: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingHistoryFetch {
    pub prefix: vocabulary::HistoryKeyPrefix,
    pub manifest: Option<p2p::HistoryManifest>,
    pub received_chunks: BTreeMap<vocabulary::ChunkIndex, Vec<u8>>,
    pub records_requested_at: Option<replica_sync::ElapsedSinceAppStart>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KademliaHistoryState {
    pub is_enabled: bool,
    pub prefix: Option<vocabulary::HistoryKeyPrefix>,
    pub liveness: vocabulary::ZoneLiveness,
    pub fetch_retries: u32,
    pub max_fetch_retries: u32,
    pub per_zone_bytes: vocabulary::HistoryByteCount,
    pub record_ttl: std::time::Duration,
    pub pending_fetch: Option<PendingHistoryFetch>,
}

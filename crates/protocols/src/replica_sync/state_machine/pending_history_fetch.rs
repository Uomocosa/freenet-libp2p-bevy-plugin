use std::collections::BTreeMap;

use crate::p2p;
use crate::replica_sync;
use vocabulary;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingHistoryFetch {
    pub prefix: vocabulary::HistoryKeyPrefix,
    pub manifest: Option<p2p::HistoryManifest>,
    pub received_chunks: BTreeMap<vocabulary::ChunkIndex, Vec<u8>>,
    pub records_requested_at: Option<replica_sync::ElapsedSinceAppStart>,
}

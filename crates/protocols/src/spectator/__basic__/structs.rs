use std::collections::BTreeMap;

use crate::p2p;
use vocabulary;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PendingHistory {
    pub manifest: Option<p2p::HistoryManifest>,
    pub chunks: BTreeMap<vocabulary::ChunkIndex, Vec<u8>>,
}

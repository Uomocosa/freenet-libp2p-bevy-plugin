use std::collections::BTreeMap;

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

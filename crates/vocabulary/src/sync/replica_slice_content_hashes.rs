use crate::ReplicaSliceContentHash;
use crate::ReplicaSliceIndex;

/// Content hashes for replica slices.
pub type ReplicaSliceContentHashes = Vec<(ReplicaSliceIndex, ReplicaSliceContentHash)>;

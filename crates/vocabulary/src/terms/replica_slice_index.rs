use derive_more::Deref;
use serde::{Deserialize, Serialize};

/// Index of a replica slice.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Deref,
)]
pub struct ReplicaSliceIndex(pub u32);

use serde::{Deserialize, Serialize};

use vocabulary;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReplicaWireResponse {
    Page {
        zone: vocabulary::ZoneName,
        page: u32,
        total: u32,
        data: Vec<u8>,
    },
    Missing {
        zone: vocabulary::ZoneName,
    },
    Slice {
        zone: vocabulary::ZoneName,
        index: vocabulary::ReplicaSliceIndex,
        data: Vec<u8>,
    },
}

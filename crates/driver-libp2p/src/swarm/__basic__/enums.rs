use serde::{Deserialize, Serialize};

use freenet_libp2p_bevy_core::{identity, replica_sync};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReplicaWireResponse {
    Page {
        zone: identity::ZoneName,
        page: u32,
        total: u32,
        data: Vec<u8>,
    },
    Missing {
        zone: identity::ZoneName,
    },
    Slice {
        zone: identity::ZoneName,
        index: replica_sync::ReplicaSliceIndex,
        data: Vec<u8>,
    },
}

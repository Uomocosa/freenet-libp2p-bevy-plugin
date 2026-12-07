use serde::{Deserialize, Serialize};

use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;
use freenet_libp2p_bevy_core::replica_sync;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReplicaWireRequest {
    Replica {
        zone: identity::ZoneName,
        page: u32,
    },
    Slice {
        zone: identity::ZoneName,
        index: replica_sync::ReplicaSliceIndex,
    },
}

impl ReplicaWireRequest {
    #[must_use]
    pub fn engine_request(&self) -> p2p::ReplicaRequest {
        match self {
            Self::Replica { zone, .. } => p2p::ReplicaRequest::Replica { zone: zone.clone() },
            Self::Slice { zone, index } => p2p::ReplicaRequest::Slice {
                zone: zone.clone(),
                index: *index,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::swarm;
    use freenet_libp2p_bevy_core::identity;
    use freenet_libp2p_bevy_core::p2p;
    use freenet_libp2p_bevy_core::replica_sync;

    #[test]
    fn test_usage() {
        let zone = identity::ZoneName::from("zone");
        let paged = swarm::ReplicaWireRequest::Replica {
            zone: zone.clone(),
            page: 2,
        };
        assert_eq!(
            paged.engine_request(),
            p2p::ReplicaRequest::Replica { zone: zone.clone() }
        );
        let index = replica_sync::ReplicaSliceIndex(3);
        let slice = swarm::ReplicaWireRequest::Slice {
            zone: zone.clone(),
            index,
        };
        assert_eq!(
            slice.engine_request(),
            p2p::ReplicaRequest::Slice { zone, index }
        );
    }
}

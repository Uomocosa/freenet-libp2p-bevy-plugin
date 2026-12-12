use serde::{Deserialize, Serialize};

use leyline_protocols::replica_sync;
use vocabulary;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReplicaWireRequest {
    Replica {
        zone: vocabulary::ZoneName,
        page: u32,
    },
    Slice {
        zone: vocabulary::ZoneName,
        index: replica_sync::ReplicaSliceIndex,
    },
}

impl ReplicaWireRequest {
    #[must_use]
    pub fn engine_request(&self) -> vocabulary::ReplicaRequest {
        match self {
            Self::Replica { zone, .. } => {
                vocabulary::ReplicaRequest::Replica { zone: zone.clone() }
            }
            Self::Slice { zone, index } => vocabulary::ReplicaRequest::Slice {
                zone: zone.clone(),
                index: *index,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::swarm;

    use leyline_protocols::replica_sync;
    use vocabulary;

    #[test]
    fn test_usage() {
        let zone = vocabulary::ZoneName::from("zone");
        let paged = swarm::ReplicaWireRequest::Replica {
            zone: zone.clone(),
            page: 2,
        };
        assert_eq!(
            paged.engine_request(),
            vocabulary::ReplicaRequest::Replica { zone: zone.clone() }
        );
        let index = replica_sync::ReplicaSliceIndex(3);
        let slice = swarm::ReplicaWireRequest::Slice {
            zone: zone.clone(),
            index,
        };
        assert_eq!(
            slice.engine_request(),
            vocabulary::ReplicaRequest::Slice { zone, index }
        );
    }
}

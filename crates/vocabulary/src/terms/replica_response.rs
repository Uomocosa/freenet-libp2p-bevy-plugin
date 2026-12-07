use serde::{Deserialize, Serialize};

use crate::{ReplicaSliceIndex, ZoneName};

/// Response to a replica request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReplicaResponse {
    /// The whole serialized replica; the driver pages it on the wire if it must.
    Replica {
        zone: ZoneName,
        data: Vec<u8>,
    },
    Missing {
        zone: ZoneName,
    },
    Slice {
        zone: ZoneName,
        index: ReplicaSliceIndex,
        data: Vec<u8>,
    },
}

#[cfg(test)]
mod tests {
    use super::ReplicaResponse;
    use crate::{ReplicaSliceIndex, ZoneName};

    #[test]
    fn test_usage() {
        let response = ReplicaResponse::Replica {
            zone: ZoneName::from("zone"),
            data: vec![1, 2, 3],
        };
        assert!(matches!(response, ReplicaResponse::Replica { .. }));
        let slice = ReplicaResponse::Slice {
            zone: ZoneName::from("zone"),
            index: ReplicaSliceIndex(0),
            data: vec![4],
        };
        assert!(matches!(slice, ReplicaResponse::Slice { .. }));
        let missing = ReplicaResponse::Missing {
            zone: ZoneName::from("zone"),
        };
        assert!(matches!(missing, ReplicaResponse::Missing { .. }));
    }
}

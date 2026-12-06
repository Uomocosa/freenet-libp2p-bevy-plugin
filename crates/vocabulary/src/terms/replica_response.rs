use serde::{Deserialize, Serialize};

use crate::{ReplicaSliceIndex, ZoneName};

/// Response to a replica request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReplicaResponse {
    /// page = message paging of the serialized whole replica (transitional; a later job moves paging into the driver).
    Replica {
        zone: ZoneName,
        page: u32,
        total: u32,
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
            page: 0,
            total: 1,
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

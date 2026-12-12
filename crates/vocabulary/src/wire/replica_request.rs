use serde::{Deserialize, Serialize};

use crate::{ReplicaSliceIndex, ZoneName};

/// A peer's request for a whole replica of a zone, or for one slice of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReplicaRequest {
    Replica {
        zone: ZoneName,
    },
    Slice {
        zone: ZoneName,
        index: ReplicaSliceIndex,
    },
}

#[cfg(test)]
mod tests {
    use crate::ZoneName;

    use super::ReplicaRequest;

    #[test]
    fn test_usage() {
        let request = ReplicaRequest::Replica {
            zone: ZoneName::from("zone"),
        };
        assert!(matches!(request, ReplicaRequest::Replica { .. }));
    }
}

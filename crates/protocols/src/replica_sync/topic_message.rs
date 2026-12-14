use serde::{Deserialize, Serialize};

use vocabulary;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TopicMessage<Op> {
    ApplyThisOp {
        zone: vocabulary::ZoneName,
        meta: vocabulary::OpMeta,
        op: Op,
    },
    CompareSliceContentHashes {
        zone: vocabulary::ZoneName,
        hashes: vocabulary::ReplicaSliceContentHashes,
    },
    SpectatorLease {
        zone: vocabulary::ZoneName,
        spectator: vocabulary::PeerId,
        until: vocabulary::UnixTime,
    },
}

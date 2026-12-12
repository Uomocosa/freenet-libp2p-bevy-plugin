use bevy::prelude::SystemSet;
use serde::{Deserialize, Serialize};

use vocabulary;

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReplicaSyncSet {
    Input,
    Drive,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReplicaSyncTopicMessage<Op> {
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

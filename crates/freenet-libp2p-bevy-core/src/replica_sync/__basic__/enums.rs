use bevy::prelude::SystemSet;
use serde::{Deserialize, Serialize};

use crate::replica_sync;
use crate::time;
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
        meta: replica_sync::OpMeta,
        op: Op,
    },
    CompareSliceContentHashes {
        zone: vocabulary::ZoneName,
        hashes: replica_sync::ReplicaSliceContentHashes,
    },
    SpectatorLease {
        zone: vocabulary::ZoneName,
        spectator: vocabulary::PeerId,
        until: time::UnixTime,
    },
}

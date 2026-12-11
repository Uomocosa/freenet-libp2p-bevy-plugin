use crate::p2p;
use crate::replica_sync;
use vocabulary;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Phase {
    #[default]
    Idle,
    FetchingSnapshotFromZoneMember,
    FetchingHistoryFromKademlia,
    Ready,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Input<Op> {
    Joined {
        zone: vocabulary::ZoneName,
        prefix: p2p::HistoryKeyPrefix,
        members: Vec<vocabulary::PeerId>,
        liveness: replica_sync::state_machine::ZoneLiveness,
    },
    Members {
        members: Vec<vocabulary::PeerId>,
        prefix: p2p::HistoryKeyPrefix,
        liveness: replica_sync::state_machine::ZoneLiveness,
    },
    Remote {
        zone: vocabulary::ZoneName,
        meta: replica_sync::OpMeta,
        op: Op,
    },
    ReplicaReceivedFromZoneMember {
        zone: vocabulary::ZoneName,
        data: Vec<u8>,
    },
    ReplicaRequestedByZoneMember {
        id: p2p::ReplyId,
        zone: vocabulary::ZoneName,
    },
    SnapshotMissingFromZoneMember,
    RequestToZoneMemberFailed {
        from: vocabulary::PeerId,
    },
    HistoryWriteTimerFired,
    HistoryRecordFound {
        id: p2p::ZoneHistoryRecordKind,
        value: Vec<u8>,
    },
    HistoryRecordNotFound {
        id: p2p::ZoneHistoryRecordKind,
    },
    AntiEntropyTimerFired {
        local: replica_sync::ReplicaSliceContentHashes,
    },
    RemoteSliceContentHashes {
        from: vocabulary::PeerId,
        local: replica_sync::ReplicaSliceContentHashes,
        remote: replica_sync::ReplicaSliceContentHashes,
    },
    ReplicaSliceRequested {
        id: p2p::ReplyId,
        zone: vocabulary::ZoneName,
        index: replica_sync::ReplicaSliceIndex,
    },
    ReplicaSliceReceived {
        from: vocabulary::PeerId,
        zone: vocabulary::ZoneName,
        index: replica_sync::ReplicaSliceIndex,
        data: Vec<u8>,
    },
    ReplicaSliceRequestFailed {
        from: vocabulary::PeerId,
        index: replica_sync::ReplicaSliceIndex,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Output<Op> {
    FetchReplicaFromZoneMember {
        peer: vocabulary::PeerId,
        zone: vocabulary::ZoneName,
    },
    SendReplicaToZoneMember {
        id: p2p::ReplyId,
        zone: vocabulary::ZoneName,
    },
    Merge {
        bytes: Vec<u8>,
    },
    Apply {
        meta: replica_sync::OpMeta,
        op: Op,
    },
    GetHistoryRecord {
        id: p2p::ZoneHistoryRecordKind,
    },
    MergeAndWriteHistory {
        prefix: p2p::HistoryKeyPrefix,
        stored_manifest: Option<p2p::HistoryManifest>,
        stored_snapshot: Option<Vec<u8>>,
    },
    ZoneGone {
        zone: vocabulary::ZoneName,
    },
    HistoryUnavailable {
        zone: vocabulary::ZoneName,
    },
    PublishSliceContentHashes {
        zone: vocabulary::ZoneName,
        hashes: replica_sync::ReplicaSliceContentHashes,
    },
    FetchReplicaSlice {
        peer: vocabulary::PeerId,
        zone: vocabulary::ZoneName,
        index: replica_sync::ReplicaSliceIndex,
    },
    SendReplicaSlice {
        id: p2p::ReplyId,
        zone: vocabulary::ZoneName,
        index: replica_sync::ReplicaSliceIndex,
    },
}

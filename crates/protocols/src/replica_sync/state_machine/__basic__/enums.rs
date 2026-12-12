use crate::p2p;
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
        prefix: vocabulary::HistoryKeyPrefix,
        members: Vec<vocabulary::PeerId>,
        liveness: vocabulary::ZoneLiveness,
    },
    Members {
        members: Vec<vocabulary::PeerId>,
        prefix: vocabulary::HistoryKeyPrefix,
        liveness: vocabulary::ZoneLiveness,
    },
    Remote {
        zone: vocabulary::ZoneName,
        meta: vocabulary::OpMeta,
        op: Op,
    },
    ReplicaReceivedFromZoneMember {
        zone: vocabulary::ZoneName,
        data: Vec<u8>,
    },
    ReplicaRequestedByZoneMember {
        id: vocabulary::ReplyId,
        zone: vocabulary::ZoneName,
    },
    SnapshotMissingFromZoneMember,
    RequestToZoneMemberFailed {
        from: vocabulary::PeerId,
    },
    HistoryWriteTimerFired,
    HistoryRecordFound {
        id: vocabulary::ZoneHistoryRecordKind,
        value: Vec<u8>,
    },
    HistoryRecordNotFound {
        id: vocabulary::ZoneHistoryRecordKind,
    },
    AntiEntropyTimerFired {
        local: vocabulary::ReplicaSliceContentHashes,
    },
    RemoteSliceContentHashes {
        from: vocabulary::PeerId,
        local: vocabulary::ReplicaSliceContentHashes,
        remote: vocabulary::ReplicaSliceContentHashes,
    },
    ReplicaSliceRequested {
        id: vocabulary::ReplyId,
        zone: vocabulary::ZoneName,
        index: vocabulary::ReplicaSliceIndex,
    },
    ReplicaSliceReceived {
        from: vocabulary::PeerId,
        zone: vocabulary::ZoneName,
        index: vocabulary::ReplicaSliceIndex,
        data: Vec<u8>,
    },
    ReplicaSliceRequestFailed {
        from: vocabulary::PeerId,
        index: vocabulary::ReplicaSliceIndex,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Output<Op> {
    FetchReplicaFromZoneMember {
        peer: vocabulary::PeerId,
        zone: vocabulary::ZoneName,
    },
    SendReplicaToZoneMember {
        id: vocabulary::ReplyId,
        zone: vocabulary::ZoneName,
    },
    Merge {
        bytes: Vec<u8>,
    },
    Apply {
        meta: vocabulary::OpMeta,
        op: Op,
    },
    GetHistoryRecord {
        id: vocabulary::ZoneHistoryRecordKind,
    },
    MergeAndWriteHistory {
        prefix: vocabulary::HistoryKeyPrefix,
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
        hashes: vocabulary::ReplicaSliceContentHashes,
    },
    FetchReplicaSlice {
        peer: vocabulary::PeerId,
        zone: vocabulary::ZoneName,
        index: vocabulary::ReplicaSliceIndex,
    },
    SendReplicaSlice {
        id: vocabulary::ReplyId,
        zone: vocabulary::ZoneName,
        index: vocabulary::ReplicaSliceIndex,
    },
}

use crate::p2p;
use vocabulary;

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

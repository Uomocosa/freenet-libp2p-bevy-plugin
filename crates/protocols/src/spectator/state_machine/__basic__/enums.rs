use crate::replica_sync;
use vocabulary;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SpectatePhase {
    #[default]
    Idle,
    FetchingSnapshot,
    Live,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpectateInput<Op, Snap> {
    Snapshot {
        history_prefix: vocabulary::HistoryKeyPrefix,
        snapshot: Snap,
    },
    Topic(replica_sync::ReplicaSyncTopicMessage<Op>),
    RemoteSliceContentHashes {
        from: vocabulary::PeerId,
        zone: vocabulary::ZoneName,
        local: vocabulary::ReplicaSliceContentHashes,
        remote: vocabulary::ReplicaSliceContentHashes,
    },
    SliceReceived {
        zone: vocabulary::ZoneName,
        index: vocabulary::ReplicaSliceIndex,
        snapshot: Snap,
    },
    Players(Vec<vocabulary::PeerId>),
    LocalPeer(Option<vocabulary::PeerId>),
    Tick,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpectateOutput<Op, Snap> {
    Subscribe(vocabulary::Topic),
    Unsubscribe(vocabulary::Topic),
    WatchZone(vocabulary::ZoneName),
    UnwatchZone(vocabulary::ZoneName),
    GetHistoryRecord(vocabulary::ZoneHistoryRecordKind),
    RequestSlice {
        from: vocabulary::PeerId,
        index: vocabulary::ReplicaSliceIndex,
    },
    Publish(replica_sync::ReplicaSyncTopicMessage<Op>),
    PublishLease {
        zone: vocabulary::ZoneName,
        spectator: vocabulary::PeerId,
        until: vocabulary::UnixTime,
    },
    Merge(Snap),
    Apply {
        meta: vocabulary::OpMeta,
        op: Op,
    },
    RepairFinished,
}

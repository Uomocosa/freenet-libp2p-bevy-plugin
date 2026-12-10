use crate::p2p;
use crate::replica_sync;
use crate::time;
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
        history_prefix: p2p::HistoryKeyPrefix,
        snapshot: Snap,
    },
    Topic(replica_sync::ReplicaSyncTopicMessage<Op>),
    RemoteSliceContentHashes {
        from: vocabulary::PeerId,
        zone: vocabulary::ZoneName,
        local: replica_sync::ReplicaSliceContentHashes,
        remote: replica_sync::ReplicaSliceContentHashes,
    },
    SliceReceived {
        zone: vocabulary::ZoneName,
        index: replica_sync::ReplicaSliceIndex,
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
    GetHistoryRecord(p2p::ZoneHistoryRecordKind),
    RequestSlice {
        from: vocabulary::PeerId,
        index: replica_sync::ReplicaSliceIndex,
    },
    Publish(replica_sync::ReplicaSyncTopicMessage<Op>),
    PublishLease {
        zone: vocabulary::ZoneName,
        spectator: vocabulary::PeerId,
        until: time::UnixTime,
    },
    Merge(Snap),
    Apply {
        meta: replica_sync::OpMeta,
        op: Op,
    },
    RepairFinished,
}

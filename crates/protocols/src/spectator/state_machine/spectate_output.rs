use crate::replica_sync;
use vocabulary;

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
    Publish(replica_sync::TopicMessage<Op>),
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

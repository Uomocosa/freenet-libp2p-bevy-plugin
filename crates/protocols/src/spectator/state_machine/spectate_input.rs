use crate::replica_sync;
use vocabulary;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpectateInput<Op, Snap> {
    Snapshot {
        history_prefix: vocabulary::HistoryKeyPrefix,
        snapshot: Snap,
    },
    Topic(replica_sync::TopicMessage<Op>),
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

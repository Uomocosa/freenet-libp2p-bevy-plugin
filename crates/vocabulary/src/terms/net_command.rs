use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::{
    HistoryKeyPrefix, Peer, PeerId, ReplicaResponse, ReplicaSliceIndex, ReplyId, Topic,
    ZoneHistoryRecordKind, ZoneName,
};

/// What the engine asks a network driver to do, in protocol words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "bevy", derive(bevy_ecs::message::Message))]
pub enum NetCommand {
    Dial(Peer),
    AddReachablePeer(Peer),
    PutHistoryRecord {
        id: ZoneHistoryRecordKind,
        value: Vec<u8>,
        ttl: Duration,
    },
    GetHistoryRecord {
        id: ZoneHistoryRecordKind,
    },
    MeasureHistoryStore,
    RemoveHistoryRecords {
        prefix: HistoryKeyPrefix,
    },
    Subscribe {
        topic: Topic,
    },
    Unsubscribe {
        topic: Topic,
    },
    SubscribeZone {
        zone: ZoneName,
    },
    UnsubscribeZone {
        zone: ZoneName,
    },
    WatchZone {
        zone: ZoneName,
    },
    UnwatchZone {
        zone: ZoneName,
    },
    FetchReplica {
        peer_id: PeerId,
        zone: ZoneName,
        page: u32,
    },
    FetchReplicaSlice {
        peer_id: PeerId,
        zone: ZoneName,
        index: ReplicaSliceIndex,
    },
    RespondReplicaRequest {
        id: ReplyId,
        response: ReplicaResponse,
    },
    Publish {
        topic: Topic,
        data: Vec<u8>,
    },
    PeerExchange {
        peer_id: PeerId,
        data: Vec<u8>,
    },
}

#[cfg(test)]
mod tests {
    use super::NetCommand;
    use crate::{Peer, PeerId};

    #[test]
    fn test_usage() {
        let command = NetCommand::Dial(Peer {
            id: PeerId::from("peer"),
            addrs: Vec::new(),
        });
        assert!(matches!(command, NetCommand::Dial(_)));
    }
}

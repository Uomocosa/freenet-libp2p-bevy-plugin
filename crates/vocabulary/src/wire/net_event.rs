use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    ConnectionKind, HistoryByteCount, HistoryKeyPrefix, Peer, PeerAddr, PeerId, ReplicaRequest,
    ReplicaSliceIndex, ReplyId, Topic, ZoneHistoryRecordKind, ZoneName,
};

/// A protocol-level event from the network driver to the engine.
///
/// Peer lifecycle, observed addresses, history-store answers, gossip, peer
/// exchange and replica-sync traffic. Game traffic rides in `Incoming` instead.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "bevy", derive(bevy_ecs::message::Message))]
pub enum NetEvent {
    Ready(Peer),
    ObservedAddr(PeerAddr),
    PeerConnected(PeerId),
    PeerDisconnected(PeerId),
    PeerListenAddrs {
        peer_id: PeerId,
        addrs: Vec<PeerAddr>,
    },
    ConnectionEstablished {
        peer_id: PeerId,
        kind: ConnectionKind,
    },
    DialFailed {
        peer_id: PeerId,
        reason: String,
    },
    RelayReserved {
        relay_peer_id: PeerId,
    },
    HistoryRecordStored {
        id: ZoneHistoryRecordKind,
    },
    HistoryRecordPutFailed {
        id: ZoneHistoryRecordKind,
        reason: String,
    },
    HistoryRecordFound {
        id: ZoneHistoryRecordKind,
        value: Vec<u8>,
    },
    HistoryRecordNotFound {
        id: ZoneHistoryRecordKind,
    },
    HistoryStoreMeasured {
        bytes_by_prefix: BTreeMap<HistoryKeyPrefix, HistoryByteCount>,
    },
    Gossip {
        topic: Topic,
        from: PeerId,
        data: Vec<u8>,
    },
    PeerExchange {
        from: PeerId,
        data: Vec<u8>,
    },
    ReplicaRequest {
        id: ReplyId,
        from: PeerId,
        zone: ZoneName,
    },
    Replica {
        from: PeerId,
        zone: ZoneName,
        data: Vec<u8>,
    },
    SnapshotMissing {
        from: PeerId,
        zone: ZoneName,
    },
    ReplicaSyncRequestFailed {
        from: PeerId,
        request: ReplicaRequest,
    },
    ReplicaSliceRequest {
        id: ReplyId,
        from: PeerId,
        zone: ZoneName,
        index: ReplicaSliceIndex,
    },
    ReplicaSlice {
        from: PeerId,
        zone: ZoneName,
        index: ReplicaSliceIndex,
        data: Vec<u8>,
    },
}

#[cfg(test)]
mod tests {
    use crate::PeerId;

    use super::NetEvent;

    #[test]
    fn test_usage() {
        let event = NetEvent::PeerConnected(PeerId::from("peer"));
        assert!(matches!(event, NetEvent::PeerConnected(_)));
    }
}

use std::collections::BTreeMap;

use bevy::prelude::Message;
use serde::{Deserialize, Serialize};

use crate::p2p;
use crate::replica_sync;
use vocabulary;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Message)]
pub enum NetEvent {
    Ready(vocabulary::Peer),
    ObservedAddr(vocabulary::PeerAddr),
    PeerConnected(vocabulary::PeerId),
    PeerDisconnected(vocabulary::PeerId),
    PeerListenAddrs {
        peer_id: vocabulary::PeerId,
        addrs: Vec<vocabulary::PeerAddr>,
    },
    ConnectionEstablished {
        peer_id: vocabulary::PeerId,
        kind: p2p::ConnectionKind,
    },
    DialFailed {
        peer_id: vocabulary::PeerId,
        reason: String,
    },
    RelayReserved {
        relay_peer_id: vocabulary::PeerId,
    },
    HistoryRecordStored {
        id: p2p::ZoneHistoryRecordKind,
    },
    HistoryRecordPutFailed {
        id: p2p::ZoneHistoryRecordKind,
        reason: String,
    },
    HistoryRecordFound {
        id: p2p::ZoneHistoryRecordKind,
        value: Vec<u8>,
    },
    HistoryRecordNotFound {
        id: p2p::ZoneHistoryRecordKind,
    },
    HistoryStoreMeasured {
        bytes_by_prefix: BTreeMap<p2p::HistoryKeyPrefix, p2p::HistoryByteCount>,
    },
    Gossip {
        topic: vocabulary::Topic,
        from: vocabulary::PeerId,
        data: Vec<u8>,
    },
    PeerExchange {
        from: vocabulary::PeerId,
        data: Vec<u8>,
    },
    ReplicaRequest {
        id: p2p::ReplyId,
        from: vocabulary::PeerId,
        zone: vocabulary::ZoneName,
    },
    Replica {
        from: vocabulary::PeerId,
        zone: vocabulary::ZoneName,
        data: Vec<u8>,
    },
    SnapshotMissing {
        from: vocabulary::PeerId,
        zone: vocabulary::ZoneName,
    },
    ReplicaSyncRequestFailed {
        from: vocabulary::PeerId,
        request: p2p::ReplicaRequest,
    },
    ReplicaSliceRequest {
        id: p2p::ReplyId,
        from: vocabulary::PeerId,
        zone: vocabulary::ZoneName,
        index: replica_sync::ReplicaSliceIndex,
    },
    ReplicaSlice {
        from: vocabulary::PeerId,
        zone: vocabulary::ZoneName,
        index: replica_sync::ReplicaSliceIndex,
        data: Vec<u8>,
    },
}

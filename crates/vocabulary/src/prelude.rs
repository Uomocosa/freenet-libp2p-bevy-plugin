pub use crate::{
    Author, ChunkIndex, ConnectionKind, ContentHash, Deadline, EngineMailbox, GameId, GamePayload,
    HistoryByteCount, HistoryChunkId, HistoryKeyPrefix, HistoryRecordKey, Incoming, LocalPeer,
    Mailbox, NetCommand, NetEvent, OpMeta, Outgoing, Peer, PeerAddr, PeerError, PeerId,
    ReplicaRequest, ReplicaResponse, ReplicaSliceContentHash, ReplicaSliceContentHashes,
    ReplicaSliceIndex, ReplyId, SessionEntry, SessionHeader, SessionStatus, SessionVersion,
    ShortPeerId, Topic, UnixTime, Username, Zone, ZoneHistoryRecordKind, ZoneLiveness, ZoneName,
};

#[cfg(feature = "bevy")]
pub use crate::{ChosenDriver, NetworkDriver};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage() {
        let game_id = GameId::from("game");
        let peer_id = PeerId::from("peer");
        assert_eq!(game_id.as_str(), "game");
        assert_eq!(peer_id.as_str(), "peer");
    }
}

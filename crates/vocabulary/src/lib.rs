pub mod prelude;

mod archive;
mod contracts;
mod identity;
mod lobby;
mod macros;
mod scope;
mod sync;
mod time;
mod wire;

pub use archive::{
    ChunkIndex, ContentHash, HistoryByteCount, HistoryChunkId, HistoryKeyPrefix, HistoryRecordKey,
    ZoneHistoryRecordKind,
};
#[cfg(feature = "bevy")]
pub use contracts::{ChosenDriver, NetworkDriver};
pub use contracts::{EngineMailbox, GamePayload, Incoming, Mailbox, Outgoing};
pub use identity::{LocalPeer, Peer, PeerAddr, PeerError, PeerId, ShortPeerId, Username};
pub use lobby::{GameId, SessionEntry, SessionHeader, SessionStatus, SessionVersion};
pub use scope::{Topic, Zone, ZoneLiveness, ZoneName};
pub use sync::{
    Author, OpMeta, ReplicaSliceContentHash, ReplicaSliceContentHashes, ReplicaSliceIndex,
};
pub use time::{Deadline, UnixTime};
pub use wire::{ConnectionKind, NetCommand, NetEvent, ReplicaRequest, ReplicaResponse, ReplyId};

#[path = "../mtds/mod.rs"]
mod mtds;

#[cfg(test)]
mod testing;

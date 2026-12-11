pub use vocabulary::prelude::*;

pub use crate::{
    direct_dial::{
        Config, Friend, FriendAddressError, FriendAddressSubmitted, FriendPresence, FriendView,
        FriendsPlugin, FriendsView, KnownPeerKind, OwnAddress, OwnShareAddress,
    },
    p2p::{
        Command, Event, Held, HistoryByteCount, Link, LocalPeer, NetEvent, NetPlugin, ObservedAddr,
        PendingEvents, REPLICA_PAGE_BYTES, Released, ReplicaRequest, ZoneHolder, ZoneSubscriptions,
    },
    peers::TrackingPlugin,
    presence::PeerPresence,
    replica_sync::{
        HistoryConfig, JoinFailure, OpLog, OpMeta, PendingOps, ReplicaSyncSet, SyncPlugin,
    },
    spectator::{
        SpectateCommand, SpectateFreshness, SpectateSlot, Spectated, SpectatorCount,
        SpectatorPlugin,
    },
};

#[cfg(feature = "ui")]
pub use crate::ui::floating::UiPlugin;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage() {
        let held = Held::Again { holds: 2 };
        let game_id = GameId::from("game");
        assert!(matches!(held, Held::Again { holds: 2 }));
        assert_eq!(game_id.as_str(), "game");
    }
}

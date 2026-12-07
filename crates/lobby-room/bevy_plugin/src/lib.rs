pub use driver_libp2p::plugin;
pub use freenet_libp2p_bevy_core::{
    direct_dial, identity, p2p, peers, presence, replica_sync, spectator, time,
};

pub mod discovery;
pub mod freenet;
mod lobby_room_plugins;
pub mod peek;
#[cfg(feature = "testing")]
pub mod testing;
#[cfg(feature = "ui")]
pub mod ui;
pub use lobby_room_plugins::LobbyRoomPlugins;

#[path = "../mtds/mod.rs"]
mod mtds;

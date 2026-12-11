#[cfg(feature = "embedded-node")]
pub use leyline_freenet as freenet_node;
pub use leyline_libp2p::plugin;
pub use leyline_protocols::*;
pub use leyline_protocols::{direct_dial, p2p, peers, presence, replica_sync, spectator, time};
pub use vocabulary;
pub use vocabulary::game_id;

pub mod discovery;
mod lobby_room_plugins;
pub mod peek;
pub mod prelude;
#[cfg(feature = "testing")]
pub mod testing;
#[cfg(feature = "ui")]
pub mod ui;
pub use lobby_room_plugins::LobbyRoomPlugins;

#[path = "../mtds/mod.rs"]
mod mtds;

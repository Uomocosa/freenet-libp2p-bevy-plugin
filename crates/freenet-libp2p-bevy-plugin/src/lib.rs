#[cfg(feature = "embedded-node")]
pub use leyline_freenet as freenet_node;
pub use leyline_libp2p::plugin;
pub use leyline_protocols::*;
#[cfg(feature = "lobby-room")]
pub use lobby_room_plugin as lobby_room;
pub use vocabulary;
pub use vocabulary::game_id;

#[cfg(feature = "testing")]
pub mod testing {
    #[cfg(feature = "e2e")]
    pub use leyline_e2e_orchestrator::testing::*;
    pub use leyline_libp2p::testing::{
        FakeNetworkPlugin, Swarms, gossipsub_message_event, kademlia_record_found, log_players,
        loop_state, net_event_from_kademlia_result, network_node,
    };
    #[cfg(not(feature = "e2e"))]
    pub use leyline_protocols::testing::*;
}

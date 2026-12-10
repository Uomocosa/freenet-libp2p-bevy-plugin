pub use driver_libp2p::plugin;
pub use freenet_libp2p_bevy_core::identity::game_id;
pub use freenet_libp2p_bevy_core::*;
#[cfg(feature = "lobby-room")]
pub use freenet_libp2p_bevy_lobby_room as lobby_room;
#[cfg(feature = "embedded-node")]
pub use leyline_freenet as freenet_node;

#[cfg(feature = "testing")]
pub mod testing {
    pub use driver_libp2p::testing::{
        FakeNetworkPlugin, Swarms, gossipsub_message_event, kademlia_record_found, log_players,
        loop_state, net_event_from_kademlia_result, network_node,
    };
    #[cfg(not(feature = "e2e"))]
    pub use freenet_libp2p_bevy_core::testing::*;
    #[cfg(feature = "e2e")]
    pub use leyline_e2e_orchestrator::testing::*;
}

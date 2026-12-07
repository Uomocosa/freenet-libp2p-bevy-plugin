pub use driver_libp2p::plugin;
pub use freenet_libp2p_bevy_core::identity::game_id;
pub use freenet_libp2p_bevy_core::*;
#[cfg(feature = "lobby-room")]
pub use freenet_libp2p_bevy_lobby_room as lobby_room;

#[cfg(feature = "testing")]
pub mod testing {
    pub use driver_libp2p::testing::{
        FakeNetworkPlugin, gossipsub_message_event, kademlia_record_found,
        libp2p_event_from_kademlia_result, loop_state, network_node, task_override,
    };
    pub use freenet_libp2p_bevy_core::testing::*;
}

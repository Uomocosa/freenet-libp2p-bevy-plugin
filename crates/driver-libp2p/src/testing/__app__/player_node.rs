use crate::plugin;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::replica_sync;
use freenet_libp2p_bevy_core::testing as core_testing;

#[must_use]
pub fn player_node(game: &identity::GameId, mode: plugin::TransportMode) -> core_testing::TestApp {
    let mut app = core_testing::TestApp::new();
    app.add_plugins(plugin::P2PPlugin(
        plugin::Config::<core_testing::DummyMessage>::new(mode, plugin::MdnsMode::Disabled)
            .with_game(game.clone()),
    ));
    app.add_plugins(
        replica_sync::SyncPlugin::<core_testing::KeyValueMap>::new(game.clone())
            .with_anti_entropy_config(Some(replica_sync::AntiEntropyConfig::default()))
            .with_history_config(None),
    );
    app.update();
    app
}

// no test_usage necessary

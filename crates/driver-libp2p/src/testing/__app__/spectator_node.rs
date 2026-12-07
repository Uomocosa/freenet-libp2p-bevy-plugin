use std::time::Duration;

use crate::plugin;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::replica_sync;
use freenet_libp2p_bevy_core::spectator;
use freenet_libp2p_bevy_core::testing as core_testing;

#[must_use]
pub fn spectator_node(
    game: &identity::GameId,
    history: Option<replica_sync::HistoryConfig>,
    mode: plugin::TransportMode,
) -> core_testing::TestApp {
    let mut app = core_testing::TestApp::new();
    app.add_plugins(plugin::P2PPlugin(
        plugin::Config::<core_testing::DummyMessage>::new(mode, plugin::MdnsMode::Disabled)
            .with_game(game.clone())
            .with_gossipsub(plugin::GossipsubConfig {
                heartbeat: Duration::from_millis(10),
                ..plugin::GossipsubConfig::default()
            })
            .with_ready_debounce(Duration::from_millis(10)),
    ));
    app.add_plugins(
        replica_sync::SyncPlugin::<core_testing::KeyValueMap>::new(game.clone())
            .with_anti_entropy_config(None)
            .with_history_config(history),
    );
    app.add_plugins(spectator::SpectatorPlugin::<core_testing::KeyValueMap>::new(game.clone()));
    app.update();
    app
}

// no test_usage necessary

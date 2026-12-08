use crate::plugin;
use crate::testing;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;
use freenet_libp2p_bevy_core::peers;
use freenet_libp2p_bevy_core::replica_sync;
use freenet_libp2p_bevy_core::spectator;
use freenet_libp2p_bevy_core::testing as core_testing;
use freenet_libp2p_bevy_core::time;

pub fn spectator_pair(
    mode: plugin::TransportMode,
) -> Result<(testing::Swarms, identity::ZoneName, p2p::HistoryKeyPrefix), String> {
    let game = identity::GameId::from("game-spectator");
    let zone = identity::ZoneName::from("zone-spectator");
    let mut swarms =
        testing::Swarms::<core_testing::DummyMessage>::new(&game, 2, mode, |index, app| {
            app.add_plugins(
                replica_sync::SyncPlugin::<core_testing::KeyValueMap>::new(game.clone())
                    .with_anti_entropy_config(None)
                    .with_history_config(if index == 0 {
                        Some(core_testing::history_config())
                    } else {
                        None
                    }),
            );
            app.add_plugins(
                spectator::SpectatorPlugin::<core_testing::KeyValueMap>::new(game.clone()),
            );
        });
    swarms.ready()?;
    let spectator_id = swarms.peer(1)?.id.clone();
    swarms
        .app_mut(1)?
        .world_mut()
        .spawn((peers::Peer::from(spectator_id), peers::Me));
    swarms.dial(1, 0)?;
    let prefix = p2p::HistoryKeyPrefix::new(&game, &zone, time::UnixTime::now());
    core_testing::join_player(swarms.app_mut(0)?, &zone, &prefix);
    swarms
        .app_mut(0)?
        .world_mut()
        .resource_mut::<core_testing::KeyValueMap>()
        .entries
        .insert(1, 10);
    Ok((swarms, zone, prefix))
}

// no test_usage necessary

use crate::plugin;
use crate::testing;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;
use freenet_libp2p_bevy_core::peers;
use freenet_libp2p_bevy_core::replica_sync;
use freenet_libp2p_bevy_core::spectator;
use freenet_libp2p_bevy_core::testing as core_testing;

pub fn spectator_swarms<Payload: p2p::traits::Message>(
    mode: plugin::TransportMode,
    count: usize,
    history_owners: &[usize],
    dials: &[(usize, usize)],
) -> Result<testing::Swarms<Payload>, String> {
    let game = identity::GameId::from("game-spectator");
    let mut swarms = testing::Swarms::<Payload>::new(&game, count, mode, |index, app| {
        app.add_plugins(
            replica_sync::SyncPlugin::<core_testing::KeyValueMap>::new(game.clone())
                .with_anti_entropy_config(None)
                .with_history_config(if history_owners.contains(&index) {
                    Some(core_testing::history_config())
                } else {
                    None
                }),
        );
        app.add_plugins(spectator::SpectatorPlugin::<core_testing::KeyValueMap>::new(game.clone()));
    });
    swarms.ready()?;
    for index in 0..count {
        if !history_owners.contains(&index) {
            let spectator_id = swarms.peer(index)?.id.clone();
            swarms
                .app_mut(index)?
                .world_mut()
                .spawn((peers::Peer::from(spectator_id), peers::Me));
        }
    }
    for &(from, to) in dials {
        swarms.dial(from, to)?;
    }
    Ok(swarms)
}

// no test_usage necessary

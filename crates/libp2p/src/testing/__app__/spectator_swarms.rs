use crate::plugin;
use crate::testing;
use leyline_protocols::p2p;
use leyline_protocols::peers;
use leyline_protocols::replica_sync;
use leyline_protocols::spectator;
use leyline_protocols::testing as protocols_testing;
use vocabulary;

pub fn spectator_swarms<Payload: p2p::traits::Message>(
    mode: plugin::TransportMode,
    count: usize,
    history_owners: &[usize],
    dials: &[(usize, usize)],
) -> Result<testing::Swarms<Payload>, String> {
    let game = vocabulary::GameId::from("game-spectator");
    let mut swarms = testing::Swarms::<Payload>::new(&game, count, mode, |index, app| {
        app.add_plugins(
            replica_sync::SyncPlugin::<protocols_testing::KeyValueMap>::new(game.clone())
                .with_anti_entropy_config(None)
                .with_history_config(if history_owners.contains(&index) {
                    Some(protocols_testing::history_config())
                } else {
                    None
                }),
        );
        app.add_plugins(
            spectator::SpectatorPlugin::<protocols_testing::KeyValueMap>::new(game.clone()),
        );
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

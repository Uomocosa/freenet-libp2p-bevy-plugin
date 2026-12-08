use crate::plugin;
use crate::testing;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;
use freenet_libp2p_bevy_core::testing as core_testing;
use freenet_libp2p_bevy_core::time;

pub fn spectator_pair<Payload: p2p::traits::Message>(
    mode: plugin::TransportMode,
) -> Result<
    (
        testing::Swarms<Payload>,
        identity::ZoneName,
        p2p::HistoryKeyPrefix,
    ),
    String,
> {
    let zone = identity::ZoneName::from("zone-spectator");
    let mut swarms = testing::spectator_swarms(mode, 2, &[0], &[(1, 0)])?;
    let prefix = p2p::HistoryKeyPrefix::new(&swarms.game, &zone, time::UnixTime::now());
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

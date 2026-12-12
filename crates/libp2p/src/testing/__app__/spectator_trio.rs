use crate::plugin;
use crate::testing;
use leyline_protocols::testing as protocols_testing;
use vocabulary;

pub fn spectator_trio(
    mode: plugin::TransportMode,
) -> Result<
    (
        testing::Swarms,
        vocabulary::ZoneName,
        vocabulary::HistoryKeyPrefix,
    ),
    String,
> {
    let zone = vocabulary::ZoneName::from("zone-spectator");
    let mut swarms = testing::spectator_swarms(mode, 3, &[0], &[(1, 0), (2, 0)])?;
    let prefix =
        vocabulary::HistoryKeyPrefix::new(&swarms.game, &zone, vocabulary::UnixTime::now());
    protocols_testing::join_player(swarms.app_mut(0)?, &zone, &prefix);
    swarms
        .app_mut(0)?
        .world_mut()
        .resource_mut::<protocols_testing::KeyValueMap>()
        .entries
        .insert(1, 10);
    Ok((swarms, zone, prefix))
}

// no test_usage necessary

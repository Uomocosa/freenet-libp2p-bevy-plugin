use crate::plugin;
use crate::testing;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;
use freenet_libp2p_bevy_core::testing as core_testing;
use freenet_libp2p_bevy_core::time;

pub fn stream_and_preview(
    mode: plugin::TransportMode,
) -> Result<
    (
        testing::Swarms,
        identity::ZoneName,
        p2p::HistoryKeyPrefix,
        identity::ZoneName,
        p2p::HistoryKeyPrefix,
    ),
    String,
> {
    let stream_zone = identity::ZoneName::from("zone-spectator");
    let preview_zone = identity::ZoneName::from("zone-preview");
    let mut swarms = testing::spectator_swarms(mode, 3, &[0, 2], &[(1, 0), (1, 2)])?;
    let stream_prefix =
        p2p::HistoryKeyPrefix::new(&swarms.game, &stream_zone, time::UnixTime::now());
    let preview_prefix =
        p2p::HistoryKeyPrefix::new(&swarms.game, &preview_zone, time::UnixTime::now());
    for (player_index, zone, prefix) in [
        (0, &stream_zone, &stream_prefix),
        (2, &preview_zone, &preview_prefix),
    ] {
        core_testing::join_player(swarms.app_mut(player_index)?, zone, prefix);
        swarms
            .app_mut(player_index)?
            .world_mut()
            .resource_mut::<core_testing::KeyValueMap>()
            .entries
            .insert(1, 10);
    }
    Ok((
        swarms,
        stream_zone,
        stream_prefix,
        preview_zone,
        preview_prefix,
    ))
}

// no test_usage necessary

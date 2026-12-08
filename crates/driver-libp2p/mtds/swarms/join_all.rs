use crate::testing;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;
use freenet_libp2p_bevy_core::testing as core_testing;
use freenet_libp2p_bevy_core::time;

pub fn join_all<Payload: p2p::traits::Message>(
    swarms: &mut testing::Swarms<Payload>,
    zone: &identity::ZoneName,
) -> p2p::HistoryKeyPrefix {
    let prefix = p2p::HistoryKeyPrefix::new(&swarms.game, zone, time::UnixTime::now());
    for app in &mut swarms.apps {
        core_testing::join_player(app, zone, &prefix);
    }
    tracing::debug!(
        target: "testing",
        stage = "join_all",
        %zone,
        peer_count = swarms.apps.len(),
        "joined every peer to the zone"
    );
    prefix
}

// no test_usage necessary

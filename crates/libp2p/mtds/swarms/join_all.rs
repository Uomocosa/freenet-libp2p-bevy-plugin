use crate::testing;
use leyline_protocols::p2p;
use leyline_protocols::testing as protocols_testing;
use leyline_protocols::time;
use vocabulary;

pub fn join_all<Payload: vocabulary::GamePayload>(
    swarms: &mut testing::Swarms<Payload>,
    zone: &vocabulary::ZoneName,
) -> p2p::HistoryKeyPrefix {
    let prefix = p2p::HistoryKeyPrefix::new(&swarms.game, zone, time::UnixTime::now());
    for app in &mut swarms.apps {
        protocols_testing::join_player(app, zone, &prefix);
    }
    tracing::debug!(
        stage = "join_all",
        %zone,
        peer_count = swarms.apps.len(),
        "joined every peer to the zone"
    );
    prefix
}

// no test_usage necessary

use crate::testing;
use leyline_protocols::testing as protocols_testing;
use vocabulary;

pub fn join_all<Payload: vocabulary::GamePayload>(
    swarms: &mut testing::Swarms<Payload>,
    zone: &vocabulary::ZoneName,
) -> vocabulary::HistoryKeyPrefix {
    let prefix = vocabulary::HistoryKeyPrefix::new(&swarms.game, zone, vocabulary::UnixTime::now());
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

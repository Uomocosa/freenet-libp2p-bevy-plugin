use freenet_libp2p_bevy_plugin::time::UnixTime;
use rstest::rstest;
use std::time::Duration;

use crate::brp::{
    BrpNetwork, Network, PEER_WINDOWS, StarboardPeer, Stroke, wait_until_any_history_written,
};
use crate::common::build_package_bin;

const STROKES: &[Stroke] = &[
    Stroke(&[(200.0, 300.0), (260.0, 300.0)]),
    Stroke(&[(230.0, 309.0), (290.0, 309.0)]),
    Stroke(&[(260.0, 318.0), (320.0, 318.0)]),
    Stroke(&[(290.0, 327.0), (350.0, 327.0)]),
    Stroke(&[(320.0, 336.0), (380.0, 336.0)]),
    Stroke(&[(350.0, 345.0), (410.0, 345.0)]),
];
const ERASE_STROKES: &[Stroke] = &[
    Stroke(&[(200.0, 300.0), (260.0, 300.0)]),
    Stroke(&[(230.0, 309.0), (290.0, 309.0)]),
    Stroke(&[(260.0, 318.0), (320.0, 318.0)]),
];
const OTHERS_IN_TWO: usize = 1;
const QUIET: Duration = Duration::from_secs(3);

#[rstest]
#[ignore = "local: late joiner cannot bootstrap after peers exited (connected=0, no known peers); seam/bootstrap limitation, see report"]
#[case::local(Network::Local)]
#[ignore = "mainnet: just e2e-mainnet"]
#[case::mainnet(Network::Mainnet)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn starboard_history_room_gone(#[case] network: Network) -> Result<(), String> {
    let net = BrpNetwork::prepare_for(network).await?;
    let mut recording = net.recording("starboard_history_room_gone");
    let bin = build_package_bin("starboard_e2e", "starboard_e2e", "dev")?;
    let room = format!("brp-{}", UnixTime::now().as_secs());
    let painter = StarboardPeer::launch(&bin, "painter", &net, PEER_WINDOWS[0]).await?;
    painter.create_room(&room).await?;
    painter.wait_until_in_room(net.deadlines.action()).await?;
    let helper = StarboardPeer::launch(&bin, "helper", &net, PEER_WINDOWS[1]).await?;
    helper.join_room(&room).await?;
    helper.wait_until_in_room(net.deadlines.action()).await?;
    let watcher = StarboardPeer::launch(&bin, "watcher", &net, PEER_WINDOWS[2]).await?;
    watcher.wait_until_room_listed(&room).await?;
    painter
        .wait_until_room_has_at_least_other_members(OTHERS_IN_TWO)
        .await?;
    helper
        .wait_until_room_has_at_least_other_members(OTHERS_IN_TWO)
        .await?;
    painter.paint_all(STROKES).await?;
    helper
        .wait_until_canvas_has_content(net.deadlines.scaled(Duration::from_secs(60)))
        .await?;
    helper.erase_all(ERASE_STROKES).await?;
    painter.wait_until_canvas_stops_changing(QUIET).await?;
    helper.wait_until_canvas_stops_changing(QUIET).await?;
    wait_until_any_history_written(
        &[&painter, &helper],
        net.deadlines.scaled(Duration::from_secs(120)),
    )
    .await?;
    painter.exit().await?;
    helper.exit().await?;
    watcher.wait_until_room_gone(&room).await?;
    let late_joiner = StarboardPeer::launch(&bin, "late_joiner", &net, PEER_WINDOWS[3]).await?;
    let reason = late_joiner.join_room_expecting_failure(&room).await?;
    let painted_tiles = late_joiner.canvas_status().await?.painted_tiles;
    let is_fake = network == Network::Fake;
    if painted_tiles != 0 && !is_fake {
        return Err(format!(
            "late_joiner: painted {painted_tiles} tiles after the join failed ({reason:?})"
        ));
    }
    late_joiner.exit().await?;
    watcher.exit().await?;
    recording.mark_passed();
    Ok(())
}

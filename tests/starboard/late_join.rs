use freenet_libp2p_bevy_plugin::time::UnixTime;
use rstest::rstest;
use std::time::Duration;

use crate::brp::{
    BrpNetwork, Network, PEER_WINDOWS, StarboardPeer, Stroke, expect_canvases_converge,
};
use crate::common::build_package_bin;

const STROKES: &[Stroke] = &[
    Stroke(&[(200.0, 300.0), (260.0, 300.0)]),
    Stroke(&[(230.0, 309.0), (290.0, 309.0)]),
];
const OTHERS_IN_TWO: usize = 1;
const OTHERS_IN_THREE: usize = 2;
const CONTENT_DEADLINE: Duration = Duration::from_secs(60);
const QUIET: Duration = Duration::from_secs(3);
const CONVERGE_DEADLINE: Duration = Duration::from_secs(60);

#[rstest]
#[case::local(Network::Local)]
#[ignore = "mainnet: just e2e-mainnet"]
#[case::mainnet(Network::Mainnet)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn starboard_late_join(#[case] network: Network) -> Result<(), String> {
    let net = BrpNetwork::prepare_for(network).await?;
    let mut recording = net.recording("starboard_late_join");
    let bin = build_package_bin("starboard_e2e", "starboard_e2e", "dev")?;
    let room = format!("brp-{}", UnixTime::now().as_secs());
    let painter = StarboardPeer::launch(&bin, "painter", &net, PEER_WINDOWS[0]).await?;
    let helper = StarboardPeer::launch(&bin, "helper", &net, PEER_WINDOWS[1]).await?;
    painter.create_room(&room).await?;
    helper.join_room(&room).await?;
    painter
        .wait_until_room_has_at_least_other_members(OTHERS_IN_TWO)
        .await?;
    helper
        .wait_until_room_has_at_least_other_members(OTHERS_IN_TWO)
        .await?;
    painter.wait_until_in_room(net.deadlines.action()).await?;
    painter.paint_all(STROKES).await?;
    helper
        .wait_until_canvas_has_content(net.deadlines.scaled(CONTENT_DEADLINE))
        .await?;
    let late_joiner = StarboardPeer::launch(&bin, "late_joiner", &net, PEER_WINDOWS[2]).await?;
    late_joiner.join_room(&room).await?;
    painter
        .wait_until_room_has_at_least_other_members(OTHERS_IN_THREE)
        .await?;
    helper
        .wait_until_room_has_at_least_other_members(OTHERS_IN_THREE)
        .await?;
    late_joiner
        .wait_until_canvas_has_content(net.deadlines.scaled(CONTENT_DEADLINE))
        .await?;
    painter.wait_until_canvas_stops_changing(QUIET).await?;
    helper.wait_until_canvas_stops_changing(QUIET).await?;
    late_joiner.wait_until_canvas_stops_changing(QUIET).await?;
    expect_canvases_converge(
        &[&painter, &helper, &late_joiner],
        QUIET,
        net.deadlines.scaled(CONVERGE_DEADLINE),
    )
    .await?;
    painter.exit().await?;
    helper.exit().await?;
    late_joiner.exit().await?;
    recording.mark_passed();
    Ok(())
}

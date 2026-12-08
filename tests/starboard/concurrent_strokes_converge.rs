use freenet_libp2p_bevy_plugin::time::UnixTime;
use rstest::rstest;
use std::time::Duration;

use crate::brp::{
    BrpNetwork, Network, StarboardPeer, Stroke, expect_canvases_converge, poll_until,
};
use crate::common::build_package_bin;

const STROKE_ACROSS: Stroke = Stroke(&[
    (120.0, 200.0),
    (200.0, 204.0),
    (300.0, 200.0),
    (400.0, 196.0),
    (460.0, 200.0),
]);
const STROKE_DOWN: Stroke = Stroke(&[
    (260.0, 100.0),
    (262.0, 160.0),
    (264.0, 240.0),
    (262.0, 300.0),
]);
const ERASE_OVER_CROSSING: Stroke = Stroke(&[(240.0, 200.0), (280.0, 200.0)]);
const ALICE_WINDOW: (i32, i32) = (0, 0);
// Bob's canvas centre must sit outside Alice's window (960 px wide, centre at x=480).
const BOB_WINDOW: (i32, i32) = (481, 0);
const SETTLE: Duration = Duration::from_secs(1);
const ERASE_DEADLINE: Duration = Duration::from_secs(10);
const QUIET: Duration = Duration::from_secs(3);
const CONVERGE_DEADLINE: Duration = Duration::from_secs(60);

#[rstest]
#[case::local(Network::Local)]
#[ignore = "mainnet: just e2e-mainnet"]
#[case::mainnet(Network::Mainnet)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn concurrent_strokes_converge(#[case] network: Network) -> Result<(), String> {
    let net = BrpNetwork::prepare_for(network).await?;
    let mut recording = net.recording("concurrent_strokes_converge");
    let bin = build_package_bin("starboard_e2e", "starboard_e2e", "dev")?;
    let room = format!("brp-{}", UnixTime::now().as_secs());
    let alice = StarboardPeer::launch(&bin, "alice", &net, ALICE_WINDOW).await?;
    let bob = StarboardPeer::launch(&bin, "bob", &net, BOB_WINDOW).await?;
    alice.create_room(&room).await?;
    bob.join_room(&room).await?;
    if let Err(error) = alice.wait_until_room_has_other_members(1).await {
        return Err(format!("{error}\n{}", bob.describe().await));
    }
    bob.wait_until_room_has_other_members(1).await?;
    alice.wait_until_in_room(net.deadlines.action()).await?;
    bob.wait_until_in_room(net.deadlines.action()).await?;
    tokio::try_join!(alice.paint(STROKE_ACROSS), bob.paint(STROKE_DOWN))?;
    let before_erase = bob.wait_until_canvas_stops_changing(SETTLE).await?;
    bob.erase(ERASE_OVER_CROSSING).await?;
    poll_until(
        "bob's canvas changes after the erase",
        net.deadlines.scaled(ERASE_DEADLINE),
        async || bob.canvas_status().await,
        |status| status.hash != before_erase.hash,
    )
    .await?;
    expect_canvases_converge(
        &[&alice, &bob],
        QUIET,
        net.deadlines.scaled(CONVERGE_DEADLINE),
    )
    .await?;
    alice.exit().await?;
    bob.exit().await?;
    recording.mark_passed();
    Ok(())
}

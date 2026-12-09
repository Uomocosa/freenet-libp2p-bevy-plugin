use freenet_libp2p_bevy_plugin::time::UnixTime;
use rstest::rstest;
use std::time::Duration;

use crate::brp::{BrpNetwork, LobbySetup, Network, PEER_WINDOWS, StarboardPeer};
use crate::common::build_package_bin;

const SETTLE: Duration = Duration::from_secs(5);

#[rstest]
#[case::local(Network::Local)]
#[ignore = "mainnet: just e2e-mainnet"]
#[case::mainnet(Network::Mainnet)]
#[ignore = "testnet: real freenet on loopback"]
#[case::testnet(Network::TestNet)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn starboard_boot_race_heals(#[case] network: Network) -> Result<(), String> {
    let net = BrpNetwork::try_from_network_setup(network, LobbySetup::Absent).await?;
    let mut recording = net.recording("starboard_boot_race_heals");
    let bin = build_package_bin("starboard_e2e", "starboard_e2e", "dev")?;
    let room = format!("brp-{}", UnixTime::now().as_secs());
    let (creator, joiner) = tokio::try_join!(
        StarboardPeer::launch(&bin, "p1", &net, PEER_WINDOWS[0]),
        StarboardPeer::launch(&bin, "p2", &net, PEER_WINDOWS[1]),
    )?;
    creator.create_room(&room).await?;
    joiner.wait_until_room_listed(&room).await?;
    joiner.join_room(&room).await?;
    creator
        .wait_until_room_has_at_least_other_members(1)
        .await?;
    joiner.wait_until_room_has_at_least_other_members(1).await?;
    tokio::time::sleep(SETTLE).await;
    creator.exit().await?;
    joiner.exit().await?;
    recording.mark_passed();
    Ok(())
}

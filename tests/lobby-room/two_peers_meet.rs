use freenet_libp2p_bevy_plugin::time::UnixTime;
use rstest::rstest;

use crate::brp::{BrpNetwork, LobbyRoomPeer, Network};
use crate::common::build_package_bin;

const ALICE_WINDOW: (i32, i32) = (0, 0);
const BOB_WINDOW: (i32, i32) = (481, 0);

#[rstest]
#[case::local(Network::Local)]
#[ignore = "mainnet: just e2e-mainnet"]
#[case::mainnet(Network::Mainnet)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lobby_room_two_peers_meet(#[case] network: Network) -> Result<(), String> {
    let net = BrpNetwork::prepare_for(network).await?;
    let mut recording = net.recording("lobby_room_two_peers_meet");
    let bin = build_package_bin("lobby_room_e2e", "lobby_room_e2e", "dev")?;
    let room = format!("brp-{}", UnixTime::now().as_secs());
    let alice = LobbyRoomPeer::launch(&bin, "alice", &net, ALICE_WINDOW).await?;
    let bob = LobbyRoomPeer::launch(&bin, "bob", &net, BOB_WINDOW).await?;
    alice.create_room(&room).await?;
    bob.join_room(&room).await?;
    if let Err(error) = alice.wait_until_room_has_other_members(1).await {
        return Err(format!("{error}\n{}", bob.describe().await));
    }
    bob.wait_until_room_has_other_members(1).await?;
    alice.wait_until_hears_a_peer().await?;
    bob.wait_until_hears_a_peer().await?;
    alice.exit().await?;
    bob.exit().await?;
    recording.mark_passed();
    Ok(())
}

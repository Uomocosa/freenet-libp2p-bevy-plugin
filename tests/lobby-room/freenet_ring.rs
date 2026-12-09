use rstest::rstest;
use std::time::{Duration, Instant};

use crate::brp::{BrpNetwork, LobbyRoomPeer, Network, PEER_WINDOWS};
use crate::common::build_package_bin;

const RING_DEADLINE: Duration = Duration::from_secs(120);
const LOBBY_READY_DEADLINE: Duration = Duration::from_secs(60);

fn peer_count() -> usize {
    std::env::var("E2E_PEERS")
        .ok()
        .and_then(|raw| raw.parse().ok())
        .unwrap_or(3)
        .clamp(1, 5)
}

#[rstest]
#[ignore = "mainnet: just e2e-mainnet"]
#[case::mainnet(Network::Mainnet)]
#[ignore = "testnet: real freenet on loopback"]
#[case::testnet(Network::TestNet)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn freenet_ring(#[case] network: Network) -> Result<(), String> {
    let total = Instant::now();
    let net = BrpNetwork::prepare_for(network).await?;
    let mut recording = net.recording("freenet_ring");
    let bin = build_package_bin("lobby_room_e2e", "lobby_room_e2e", "dev")?;
    let mut peers = Vec::new();
    for index in 0..peer_count() {
        let name = format!("p{}", index.saturating_add(1));
        let window = PEER_WINDOWS
            .iter()
            .cycle()
            .nth(index)
            .copied()
            .unwrap_or((0, 0));
        peers.push(LobbyRoomPeer::launch(&bin, &name, &net, window).await?);
    }
    for (index, peer) in peers.iter().enumerate() {
        let joined = Instant::now();
        peer.wait_until_ring_joined(RING_DEADLINE).await?;
        let ring_in = joined.elapsed();
        let fetched = Instant::now();
        peer.wait_until_lobby_fetched(LOBBY_READY_DEADLINE).await?;
        eprintln!(
            "freenet_ring: {network} peer={} ring_in={:.2}s lobby_in={:.2}s",
            index.saturating_add(1),
            ring_in.as_secs_f64(),
            fetched.elapsed().as_secs_f64()
        );
    }
    for peer in peers {
        peer.exit().await?;
    }
    eprintln!(
        "freenet_ring: {network} total={:.2}s",
        total.elapsed().as_secs_f64()
    );
    recording.mark_passed();
    Ok(())
}

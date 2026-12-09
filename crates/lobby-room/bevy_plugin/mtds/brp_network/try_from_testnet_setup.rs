use std::path::PathBuf;
use std::time::{Duration, Instant};

use freenet_libp2p_bevy_core::freenet_node;
use freenet_libp2p_bevy_core::testing::harness as core_harness;

use crate::testing;

pub async fn try_from_testnet_setup(
    setup: testing::harness::LobbySetup,
    stamp: u64,
    run_dir: PathBuf,
    display: Option<core_harness::E2EDisplay>,
    deadlines: core_harness::Deadlines,
) -> Result<testing::harness::BrpNetwork, String> {
    let started = Instant::now();
    let test_net = testing::harness::TestNet::start()
        .map_err(|error| format!("testnet gateway start: {error:?}"))?;
    test_net
        .wait_for_gateway_response(Duration::from_secs(60))
        .await
        .map_err(|error| format!("testnet gateway not ready: {error:?}"))?;
    eprintln!(
        "testnet: gateway started_in={:.2}s entry={}",
        started.elapsed().as_secs_f64(),
        test_net.gateway_entry()
    );
    let gateway: freenet_node::Gateway = test_net
        .gateway_entry()
        .parse()
        .map_err(|error| format!("testnet gateway entry: {error:?}"))?;
    let token = setup.lobby_token(stamp).to_string();
    let helpers = match setup {
        testing::harness::LobbySetup::Ensured => {
            let deploy_started = Instant::now();
            let helpers = testing::harness::LobbyContractDeployer::new(Some(gateway.clone()))
                .ensure_exists_with_absence_budget(
                    &testing::harness::LobbyToken::from(token.as_str()),
                    Duration::ZERO,
                )
                .await
                .map_err(|error| format!("lobby contract not ensured: {error:?}"))?;
            eprintln!(
                "testnet: lobby contract ensured_in={:.2}s",
                deploy_started.elapsed().as_secs_f64()
            );
            helpers
        }
        testing::harness::LobbySetup::Absent => Vec::new(),
    };
    Ok(testing::harness::BrpNetwork {
        network: testing::Network::TestNet,
        token,
        deadlines,
        run_dir,
        display,
        _helper_nodes: helpers,
        freenet: None,
        _freenet_pump: None,
        _peer_port_sink_guard: None,
        _test_network: Some(test_net),
        testnet_gateway: Some(gateway),
    })
}

// no test_usage necessary

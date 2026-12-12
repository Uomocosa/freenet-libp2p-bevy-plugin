use std::path::Path;

use leyline_e2e_orchestrator::testing::harness as core_harness;

use crate::testing;
use vocabulary;

pub async fn try_from_network_setup(
    network: testing::Network,
    setup: testing::harness::LobbySetup,
) -> Result<testing::harness::BrpNetwork, String> {
    let stamp = vocabulary::UnixTime::now().as_secs();
    let run_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .join(".local-run")
        .join(format!("brp-{stamp}"));
    std::fs::create_dir_all(&run_dir).map_err(|e| format!("run dir: {e}"))?;
    let display = core_harness::E2EDisplay::from_env(&run_dir)?;
    let deadlines = core_harness::Deadlines::from(network);
    match network {
        testing::Network::Mainnet => {
            let token = setup.lobby_token(stamp).to_string();
            let helpers = match setup {
                testing::harness::LobbySetup::Ensured => {
                    testing::harness::LobbyContractDeployer::new(None)
                        .ensure_exists(&testing::harness::LobbyToken::from(token.as_str()))
                        .await
                        .map_err(|error| format!("lobby contract not ensured: {error:?}"))?
                }
                testing::harness::LobbySetup::Absent => Vec::new(),
            };
            Ok(testing::harness::BrpNetwork {
                network,
                token,
                deadlines,
                run_dir,
                display,
                _helper_nodes: helpers,
                freenet: None,
                _freenet_pump: None,
                _peer_port_sink_guard: None,
                _test_network: None,
                testnet_gateway: None,
            })
        }
        testing::Network::DirectDial => Ok(testing::harness::BrpNetwork {
            network,
            token: format!("brp-{}", core_harness::UnixNanos::now()),
            deadlines,
            run_dir,
            display,
            _helper_nodes: Vec::new(),
            freenet: None,
            _freenet_pump: None,
            _peer_port_sink_guard: None,
            _test_network: None,
            testnet_gateway: None,
        }),
        testing::Network::Local => {
            let fake = testing::harness::FakeFreenet::new();
            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<u16>();
            leyline_e2e_orchestrator::testing::harness::PeerPortSink::set(Some(tx));
            let fake_for_ports = fake.clone();
            tokio::spawn(async move {
                while let Some(port) = rx.recv().await {
                    fake_for_ports
                        .register_peer(format!("peer-{port}"), port)
                        .await;
                }
            });
            let pump = fake.spawn_pump_task();
            Ok(testing::harness::BrpNetwork {
                network,
                token: format!("brp-{}", core_harness::UnixNanos::now()),
                deadlines,
                run_dir,
                display,
                _helper_nodes: Vec::new(),
                freenet: Some(fake),
                _freenet_pump: Some(testing::harness::FakeFreenetPumpGuard::new(pump)),
                _peer_port_sink_guard: Some(testing::harness::PeerPortSinkGuard),
                _test_network: None,
                testnet_gateway: None,
            })
        }
        testing::Network::TestNet => {
            testing::harness::BrpNetwork::try_from_testnet_setup(
                setup, stamp, run_dir, display, deadlines,
            )
            .await
        }
    }
}

// no test_usage necessary

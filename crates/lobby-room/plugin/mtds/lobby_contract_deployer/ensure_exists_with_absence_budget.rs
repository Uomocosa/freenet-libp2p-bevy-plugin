use std::time::{Duration, Instant};

use leyline_freenet as freenet_node;
use vocabulary;

use crate::discovery;
use crate::testing;

const ENSURE_BUDGET: Duration = Duration::from_secs(600);

const DEPLOY_RETRY_AFTER: Duration = Duration::from_secs(5);

const DEPLOY_ATTEMPT_BUDGET: Duration = Duration::from_secs(120);

const HELPER_HOST: &str = "127.0.0.1";

pub async fn ensure_exists_with_absence_budget(
    deployer: &testing::harness::LobbyContractDeployer,
    token: &testing::harness::LobbyToken,
    absence_budget: Duration,
) -> Result<Vec<freenet_node::NodeDir>, testing::harness::LobbySetupError> {
    let gateway = deployer.as_ref().cloned();
    let started = Instant::now();
    let params = vocabulary::GameId::from(token.as_str()).contract_params();
    let instance_id = *testing::harness::LobbyContractDeployer::lobby_key(&params).id();
    let checker = freenet_node::EmbeddedNode::try_from_node_dir_and_gateway(None, gateway.clone())
        .await
        .map_err(testing::harness::LobbySetupError::NodeStart)?;
    let (checker_dir, checker_port) = (checker.node_dir, checker.websocket_port);
    let mut checker =
        leyline_freenet::Client::from_host_and_port_with_retry(HELPER_HOST, checker_port).await;
    if !absence_budget.is_zero() {
        let readable = checker
            .wait_until_get_contract::<discovery::Lobby>(instance_id, absence_budget)
            .await;
        if readable.is_ok() {
            return Ok(vec![checker_dir]);
        }
    }
    let deploy_started = Instant::now();
    let helper = freenet_node::EmbeddedNode::try_from_node_dir_and_gateway(None, gateway)
        .await
        .map_err(testing::harness::LobbySetupError::NodeStart)?;
    let (deployer_dir, deployer_port) = (helper.node_dir, helper.websocket_port);
    let mut deployer =
        leyline_freenet::Client::from_host_and_port_with_retry(HELPER_HOST, deployer_port).await;
    let mut deploy_error = None;
    let ensure_deadline = started
        .checked_add(ENSURE_BUDGET)
        .unwrap_or_else(Instant::now);
    while Instant::now()
        .checked_add(DEPLOY_ATTEMPT_BUDGET)
        .is_some_and(|attempt_floor| attempt_floor < ensure_deadline)
    {
        let attempt = deployer
            .deploy(
                discovery::LOBBY_CONTRACT_WASM,
                &params,
                &discovery::Lobby::default(),
                discovery::GATEWAY_WAIT,
            )
            .await;
        match attempt {
            Ok(_) => {
                deploy_error = None;
                break;
            }
            Err(error) => {
                deploy_error = Some(error);
                deployer = leyline_freenet::Client::from_host_and_port_with_retry(
                    HELPER_HOST,
                    deployer_port,
                )
                .await;
                tokio::time::sleep(DEPLOY_RETRY_AFTER).await;
            }
        }
    }
    eprintln!(
        "lobby contract: deploy_in={:.2}s absence_budget={:.2}s",
        deploy_started.elapsed().as_secs_f64(),
        absence_budget.as_secs_f64()
    );
    if let Some(error) = deploy_error {
        return Err(testing::harness::LobbySetupError::Deploy(error));
    }
    let remaining = ensure_deadline
        .checked_duration_since(Instant::now())
        .unwrap_or_default();
    let readable_after_deploy = checker
        .wait_until_get_contract::<discovery::Lobby>(instance_id, remaining)
        .await;
    readable_after_deploy.map_err(testing::harness::LobbySetupError::NotReadableAfterDeploy)?;
    Ok(vec![checker_dir, deployer_dir])
}

// no test_usage necessary

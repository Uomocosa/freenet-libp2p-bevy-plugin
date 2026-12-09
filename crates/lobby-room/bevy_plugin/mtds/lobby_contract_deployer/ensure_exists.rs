use std::time::Duration;

use freenet_libp2p_bevy_core::freenet_node;

use crate::testing;

const ABSENT_WINDOW: Duration = Duration::from_secs(150);

pub async fn ensure_exists(
    deployer: &testing::harness::LobbyContractDeployer,
    token: &testing::harness::LobbyToken,
) -> Result<Vec<freenet_node::NodeDir>, testing::harness::LobbySetupError> {
    deployer
        .ensure_exists_with_absence_budget(token, ABSENT_WINDOW)
        .await
}

// no test_usage necessary

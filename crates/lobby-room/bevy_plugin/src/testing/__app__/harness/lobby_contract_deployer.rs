use std::sync::Arc;
use std::time::Duration;

use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;
use freenet_libp2p_bevy_core::freenet_node;
use freenet_stdlib::prelude::{ContractCode, ContractKey, Parameters, WrappedContract};

use crate::discovery;
use crate::testing;

#[derive(Deref)]
pub struct LobbyContractDeployer(Option<freenet_node::Gateway>);

impl LobbyContractDeployer {
    #[must_use]
    pub const fn new(gateway: Option<freenet_node::Gateway>) -> Self {
        Self(gateway)
    }
}

#[atomic_delegates]
impl LobbyContractDeployer {
    pub async fn ensure_exists(
        &self,
        token: &testing::harness::LobbyToken,
    ) -> Result<Vec<freenet_node::NodeDir>, testing::harness::LobbySetupError> {
    }
    pub async fn ensure_exists_with_absence_budget(
        &self,
        token: &testing::harness::LobbyToken,
        absence_budget: Duration,
    ) -> Result<Vec<freenet_node::NodeDir>, testing::harness::LobbySetupError> {
    }
}

impl LobbyContractDeployer {
    pub(crate) fn lobby_key(params: &[u8]) -> ContractKey {
        let code = Arc::new(ContractCode::from(discovery::LOBBY_CONTRACT_WASM.to_vec()));
        let wrapped = WrappedContract::new(code, Parameters::from(params.to_vec()));
        wrapped.key
    }
}

#[cfg(test)]
mod tests {
    use super::LobbyContractDeployer;
    use crate::identity;

    #[test]
    fn test_usage() {
        let deployer = LobbyContractDeployer::new(None);
        assert!(deployer.is_none());
        let params = identity::GameId::from("lobby-e2e/ensured").contract_params();
        let first = LobbyContractDeployer::lobby_key(&params);
        assert_eq!(first, LobbyContractDeployer::lobby_key(&params));
        let other =
            LobbyContractDeployer::lobby_key(&identity::GameId::from("other").contract_params());
        assert_ne!(first, other);
        let _ = LobbyContractDeployer::ensure_exists;
        let _ = LobbyContractDeployer::ensure_exists_with_absence_budget;
    }
}

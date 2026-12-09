use crate::testing;

#[must_use]
pub fn from_env() -> testing::Network {
    let raw = std::env::var("E2E_NETWORK").unwrap_or_default();
    let trimmed = raw.trim().to_ascii_lowercase();
    match trimmed.as_str() {
        "local" => testing::Network::Local,
        "direct-dial" | "direct_dial" | "direct" => testing::Network::DirectDial,
        "testnet" => testing::Network::TestNet,
        _ => testing::Network::Mainnet,
    }
}

#[cfg(test)]
mod tests {
    use super::from_env;
    use crate::testing;

    #[test]
    fn test_usage() {
        let network = testing::Network::from_env();
        assert!(matches!(
            network,
            testing::Network::Mainnet
                | testing::Network::DirectDial
                | testing::Network::Local
                | testing::Network::TestNet
        ));
        assert_eq!(from_env(), testing::Network::from_env());
    }
}

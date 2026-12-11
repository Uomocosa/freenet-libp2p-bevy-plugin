use std::fmt;
use std::str::FromStr;

use atomic_delegate_macros::atomic_delegates;

use crate::testing;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Network {
    Mainnet,
    DirectDial,
    Local,
    TestNet,
}

#[atomic_delegates]
impl Network {
    #[must_use]
    pub fn from_env() -> Self {}
}

impl FromStr for Network {
    type Err = testing::NetworkParseError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw.to_ascii_lowercase().as_str() {
            "mainnet" => Ok(Self::Mainnet),
            "direct-dial" => Ok(Self::DirectDial),
            "local" => Ok(Self::Local),
            "testnet" => Ok(Self::TestNet),
            _ => Err(testing::NetworkParseError::UnknownNetwork {
                raw: raw.to_owned(),
            }),
        }
    }
}

impl fmt::Display for Network {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Mainnet => "mainnet",
            Self::DirectDial => "direct-dial",
            Self::Local => "local",
            Self::TestNet => "testnet",
        };
        formatter.write_str(name)
    }
}

impl Network {
    pub const fn require_real(&self, _scenario: &str) {
        match self {
            Self::Mainnet | Self::DirectDial | Self::Local | Self::TestNet => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::Network;

    #[test]
    fn test_usage() {
        assert_eq!(
            Network::from_str("mainnet").expect("mainnet"),
            Network::Mainnet
        );
        assert_eq!(
            Network::from_str("direct-dial").expect("direct-dial"),
            Network::DirectDial
        );
        assert_eq!(Network::from_str("local").expect("local"), Network::Local);
        let testnet = Network::from_str("testnet").expect("testnet");
        assert_eq!(testnet, Network::TestNet);
        assert_eq!(testnet.to_string(), "testnet");
        let error = Network::from_str("bogus").expect_err("bogus must be rejected");
        assert_eq!(
            error.to_string(),
            "unknown network `bogus`, expected one of: mainnet, direct-dial, local, testnet"
        );
        Network::from_env().require_real("probe");
        Network::Mainnet.require_real("probe");
        Network::Local.require_real("probe");
        Network::TestNet.require_real("probe");
    }
}

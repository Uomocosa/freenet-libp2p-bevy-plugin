use atomic_delegate_macros::atomic_delegates;
use clap::ValueEnum;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Network {
    Mainnet,
    DirectDial,
    Local,
}

#[atomic_delegates]
impl Network {
    #[must_use]
    pub fn from_env() -> Self {}
}

impl Network {
    pub const fn require_real(&self, _scenario: &str) {
        match self {
            Self::Mainnet | Self::DirectDial | Self::Local => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Network;
    use clap::ValueEnum;

    #[test]
    fn test_usage() {
        assert_eq!(
            Network::from_str("mainnet", false).expect("mainnet"),
            Network::Mainnet
        );
        assert_eq!(
            Network::from_str("direct-dial", false).expect("direct-dial"),
            Network::DirectDial
        );
        assert_eq!(
            Network::from_str("local", false).expect("local"),
            Network::Local
        );
        Network::from_env().require_real("probe");
        Network::Mainnet.require_real("probe");
        Network::Local.require_real("probe");
    }
}

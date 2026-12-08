use clap::Args;

use crate::testing;

#[derive(Debug, Clone, Args)]
pub struct NetworkArgs {
    #[arg(long, value_enum, default_value = "mainnet")]
    pub network: testing::Network,
}

impl NetworkArgs {
    pub const fn validate(&self) {
        match self.network {
            testing::Network::Mainnet | testing::Network::DirectDial | testing::Network::Local => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use crate::testing;

    #[test]
    fn test_usage() {
        let args = testing::NetworkArgs {
            network: testing::Network::Mainnet,
        };
        args.validate();
        assert!(matches!(args.network, testing::Network::Mainnet));
    }

    #[test]
    fn probe_parses_the_network_flags() {
        let probe = testing::NetworkArgsProbe::try_parse_from(["probe"]).expect("defaults");
        assert!(matches!(probe.network.network, testing::Network::Mainnet));
        let probe = testing::NetworkArgsProbe::try_parse_from(["probe", "--network", "local"])
            .expect("local");
        assert!(matches!(probe.network.network, testing::Network::Local));
    }
}

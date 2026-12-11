use derive_more::Deref;

use crate::testing;

#[derive(Debug, Clone, Deref)]
pub struct NetworkArgs(pub testing::Network);

impl NetworkArgs {
    pub const fn validate(&self) {
        let Self(network) = self;
        match network {
            testing::Network::Mainnet
            | testing::Network::DirectDial
            | testing::Network::Local
            | testing::Network::TestNet => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing;

    #[test]
    fn test_usage() {
        let args = testing::NetworkArgs(testing::Network::Mainnet);
        args.validate();
        assert!(matches!(*args, testing::Network::Mainnet));
        testing::NetworkArgs(testing::Network::TestNet).validate();
    }
}

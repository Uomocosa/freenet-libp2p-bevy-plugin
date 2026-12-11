use std::marker::PhantomData;

use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::{App, Plugin};

use leyline_protocols::p2p;
use leyline_protocols::testing as protocols_testing;
use vocabulary;

pub struct FakeNetworkPlugin<Payload> {
    pub network: protocols_testing::Network,
    pub peer: vocabulary::Peer,
    pub(crate) marker: PhantomData<Payload>,
}

#[atomic_delegates]
impl<Payload> From<&protocols_testing::NetworkArgs> for FakeNetworkPlugin<Payload> {
    fn from(args: &protocols_testing::NetworkArgs) -> Self {}
}

impl<Payload: p2p::traits::Message> Plugin for FakeNetworkPlugin<Payload> {
    fn build(&self, app: &mut App) {
        app.add_message::<protocols_testing::E2EExtensionEffect>();
        match self.network {
            protocols_testing::Network::Mainnet
            | protocols_testing::Network::DirectDial
            | protocols_testing::Network::Local
            | protocols_testing::Network::TestNet => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use crate::testing;
    use leyline_protocols::p2p;
    use leyline_protocols::testing as protocols_testing;

    #[test]
    fn test_usage() {
        let args = protocols_testing::NetworkArgs(protocols_testing::Network::Mainnet);
        let plugin = super::FakeNetworkPlugin::<u8>::from(&args);
        assert!(matches!(
            plugin.network,
            protocols_testing::Network::Mainnet
        ));
    }

    #[test]
    fn mainnet_build_adds_no_swarm_override() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        let args = protocols_testing::NetworkArgs(protocols_testing::Network::Mainnet);
        let plugin = testing::FakeNetworkPlugin::<u8>::from(&args);
        app.add_plugins(plugin);
        assert!(
            app.world()
                .get_resource::<p2p::DriverOverride<u8>>()
                .is_none()
        );
    }
}

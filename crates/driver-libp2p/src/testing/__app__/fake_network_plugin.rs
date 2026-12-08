use std::marker::PhantomData;

use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::{App, Plugin};

use crate::swarm;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;
use freenet_libp2p_bevy_core::testing as core_testing;

pub struct FakeNetworkPlugin<Payload> {
    pub network: core_testing::Network,
    pub orchestrator_port: Option<u16>,
    pub peer: identity::Peer,
    pub(crate) marker: PhantomData<Payload>,
}

#[atomic_delegates]
impl<Payload> From<&core_testing::NetworkArgs> for FakeNetworkPlugin<Payload> {
    fn from(args: &core_testing::NetworkArgs) -> Self {}
}

impl<Payload: p2p::traits::Message> Plugin for FakeNetworkPlugin<Payload> {
    fn build(&self, app: &mut App) {
        app.add_message::<core_testing::E2EExtensionEffect>();
        match self.network {
            core_testing::Network::Mainnet
            | core_testing::Network::DirectDial
            | core_testing::Network::Local => {}
            core_testing::Network::LocalGateways => {
                tracing::error!(target: "testing", "local-gateways network is not implemented yet");
            }
            core_testing::Network::Fake => {
                let Some(port) = self.orchestrator_port else {
                    tracing::error!(
                        target: "testing",
                        "fake network needs --orchestrator-port"
                    );
                    return;
                };
                app.insert_resource(core_testing::FakeTaskHandles::default());
                app.insert_resource(p2p::DriverOverride::<Payload>(Box::new(
                    swarm::TaskOverride::<Payload> {
                        orchestrator_port: port,
                        peer: self.peer.clone(),
                        marker: PhantomData,
                    },
                )));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use crate::testing;
    use freenet_libp2p_bevy_core::p2p;
    use freenet_libp2p_bevy_core::testing as core_testing;

    #[test]
    fn test_usage() {
        let args = core_testing::NetworkArgs {
            network: core_testing::Network::Mainnet,
            orchestrator_port: None,
        };
        let plugin = super::FakeNetworkPlugin::<u8>::from(&args);
        assert!(matches!(plugin.network, core_testing::Network::Mainnet));
    }

    #[test]
    fn mainnet_build_adds_no_swarm_override() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        let args = core_testing::NetworkArgs {
            network: core_testing::Network::Mainnet,
            orchestrator_port: None,
        };
        let plugin = testing::FakeNetworkPlugin::<u8>::from(&args);
        app.add_plugins(plugin);
        assert!(
            app.world()
                .get_resource::<p2p::DriverOverride<u8>>()
                .is_none()
        );
    }
}

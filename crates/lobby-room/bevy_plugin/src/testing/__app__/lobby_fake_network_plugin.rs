use bevy::prelude::{App, IntoScheduleConfigs, Plugin, Update};
use lele_bevy_state_machine::StateMachineSystems;

use crate::discovery;
use crate::identity;
use crate::testing;

pub struct LobbyFakeNetworkPlugin {
    pub(crate) network: testing::Network,
    pub(crate) peer: identity::Peer,
}

impl LobbyFakeNetworkPlugin {
    #[must_use]
    pub fn new<Payload>(plugin: &testing::FakeNetworkPlugin<Payload>) -> Self {
        Self {
            network: plugin.network,
            peer: plugin.peer.clone(),
        }
    }
}

impl Plugin for LobbyFakeNetworkPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            testing::bevy_systems::decode_extension_effects.before(
                StateMachineSystems::collect_inputs::<discovery::state_machine::DiscoveryState>(),
            ),
        );
        match self.network {
            testing::Network::Mainnet | testing::Network::DirectDial => {}
            testing::Network::Local => {
                app.insert_resource(discovery::LobbyTaskOverride(self.peer.clone()));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::App;

    use crate::discovery;
    use crate::testing;

    #[test]
    fn test_usage() {
        let args = testing::NetworkArgs {
            network: testing::Network::Local,
        };
        let plugin = testing::FakeNetworkPlugin::<u8>::from(&args);
        let mut app = App::new();
        app.add_plugins(super::LobbyFakeNetworkPlugin::new(&plugin));
        let task_override = app.world().resource::<discovery::LobbyTaskOverride>();
        assert_eq!(task_override.id, plugin.peer.id);
    }

    #[test]
    fn building_the_plugin_for_mainnet_inserts_no_task_override() {
        let args = testing::NetworkArgs {
            network: testing::Network::Mainnet,
        };
        let plugin = testing::FakeNetworkPlugin::<u8>::from(&args);
        let mut app = bevy::prelude::App::new();
        app.add_plugins(super::LobbyFakeNetworkPlugin::new(&plugin));
        assert!(
            app.world()
                .get_resource::<discovery::LobbyTaskOverride>()
                .is_none()
        );
    }

    #[test]
    fn building_the_plugin_for_local_inserts_a_freenet_seam_override() {
        let args = testing::NetworkArgs {
            network: testing::Network::Local,
        };
        let plugin = testing::FakeNetworkPlugin::<u8>::from(&args);
        let mut app = bevy::prelude::App::new();
        app.add_plugins(super::LobbyFakeNetworkPlugin::new(&plugin));
        let task_override = app.world().resource::<discovery::LobbyTaskOverride>();
        assert_eq!(task_override.id, plugin.peer.id);
    }
}

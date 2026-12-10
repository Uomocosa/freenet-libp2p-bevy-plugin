use bevy::app::{PluginGroup, PluginGroupBuilder};
use derive_more::Deref;

use crate::discovery;
#[cfg(feature = "ui")]
use crate::ui;

#[derive(Deref)]
pub struct LobbyRoomPlugins(pub discovery::Config);

impl PluginGroup for LobbyRoomPlugins {
    fn build(self) -> PluginGroupBuilder {
        let Self(config) = self;
        #[cfg(feature = "ui")]
        {
            PluginGroupBuilder::start::<Self>()
                .add(discovery::Plugin::new(config))
                .add(ui::discovery::LobbyRoomUiPlugin)
                .add(ui::discovery::PreviewFriendsCardPlugin)
                .add(ui::direct_dial::FriendsUiPlugin)
        }
        #[cfg(not(feature = "ui"))]
        {
            PluginGroupBuilder::start::<Self>().add(discovery::Plugin::new(config))
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use super::LobbyRoomPlugins;
    use crate::discovery;
    #[cfg(feature = "ui")]
    use crate::ui;

    #[tokio::test]
    async fn test_usage() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        let plugins = LobbyRoomPlugins(discovery::Config::default()).build();
        #[cfg(feature = "ui")]
        let plugins = plugins
            .disable::<ui::discovery::LobbyRoomUiPlugin>()
            .disable::<ui::direct_dial::FriendsUiPlugin>();
        app.add_plugins(plugins);
        assert!(app.world().get_resource::<discovery::Config>().is_some());
    }
}

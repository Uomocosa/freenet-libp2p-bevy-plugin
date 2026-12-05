use crate::p2p;
use crate::peers;
use bevy::prelude::App;
use bevy::prelude::*;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TrackingPlugin;

impl bevy::prelude::Plugin for TrackingPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<p2p::Libp2pEvent>();
        app.init_resource::<p2p::LocalPeer>();
        app.add_systems(
            Update,
            (
                peers::bevy_systems::spawn_me_on_ready,
                peers::bevy_systems::track_peer_connections,
                peers::bevy_systems::despawn_orphan_peers,
                peers::bevy_systems::despawn_orphan_zones,
            )
                .chain(),
        );
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use super::TrackingPlugin;
    use crate::identity;
    use crate::p2p;
    use crate::peers;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(TrackingPlugin);
        app.update();
        assert!(
            app.world()
                .get_resource::<Messages<p2p::Libp2pEvent>>()
                .is_some()
        );
        assert!(app.world().get_resource::<p2p::LocalPeer>().is_some());
    }

    #[test]
    fn ready_peer_becomes_the_me_entity() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.insert_resource(p2p::LocalPeer(Some(identity::Peer {
            id: identity::PeerId::from("me"),
            addrs: Vec::new(),
        })));
        app.add_plugins(TrackingPlugin);
        app.update();
        let mut found = app
            .world_mut()
            .query_filtered::<&peers::Peer, With<peers::Me>>();
        let ids: Vec<identity::PeerId> = found
            .iter(app.world())
            .map(|peer| (**peer).clone())
            .collect();
        assert_eq!(ids, vec![identity::PeerId::from("me")]);
    }

    #[test]
    fn connection_events_track_peer_entities() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(TrackingPlugin);
        let peer = identity::PeerId::from("alice");
        let connected_ids = |app: &mut App| {
            let mut found = app
                .world_mut()
                .query_filtered::<&peers::Peer, With<peers::Connected>>();
            found
                .iter(app.world())
                .map(|found_peer| (**found_peer).clone())
                .collect::<Vec<_>>()
        };
        app.world_mut()
            .write_message(p2p::Libp2pEvent::PeerConnected(peer.clone()));
        app.update();
        assert_eq!(connected_ids(&mut app), vec![peer.clone()]);
        app.world_mut()
            .write_message(p2p::Libp2pEvent::PeerDisconnected(peer));
        app.update();
        assert_eq!(connected_ids(&mut app), Vec::<identity::PeerId>::new());
    }
}

#[cfg(test)]
mod build_peers_plugin_tests {
    use bevy::prelude::Plugin;
    use bevy::prelude::*;

    use crate::p2p;
    use crate::peers;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        Plugin::build(&peers::TrackingPlugin, &mut app);
        assert!(
            app.world()
                .get_resource::<Messages<p2p::Libp2pEvent>>()
                .is_some()
        );
        assert!(app.world().get_resource::<p2p::LocalPeer>().is_some());
    }
}

use std::sync::Mutex;

use bevy::prelude::*;
use tracing::error;

use crate::discovery;
#[cfg(feature = "testing")]
use crate::freenet;
#[cfg(feature = "testing")]
use crate::testing;

pub fn spawn_lobby_task(plugin: &discovery::Plugin, app: &mut App) {
    let (target_tx, target_rx) = tokio::sync::watch::channel(Vec::new());
    let (lobby_tx, lobby_rx) = tokio::sync::mpsc::unbounded_channel();
    let (peers_tx, peers_rx) = tokio::sync::mpsc::unbounded_channel();
    app.insert_resource(discovery::HeartbeatTargetSender(target_tx));
    app.insert_resource(discovery::LobbyUpdateReceiver(Mutex::new(Some(lobby_rx))));
    app.insert_resource(discovery::FreenetPeersReceiver(Mutex::new(Some(peers_rx))));
    #[cfg(feature = "testing")]
    if let Some(task_override) = app
        .world_mut()
        .remove_resource::<discovery::LobbyTaskOverride>()
    {
        let config = (**plugin).clone();
        let outbox = testing::FreenetOutbox::default();
        let freenet_peer = freenet::FreenetPeer {
            id: freenet::FreenetPeerId::from("fake-gateway"),
            addr: std::net::SocketAddr::from(([127, 0, 0, 1], 1)),
        };
        let sent_gateway = peers_tx.send(vec![freenet_peer]).is_ok();
        tracing::debug!(
            target: "testing",
            sent_gateway,
            me = %task_override.id.as_str(),
            room_size = ?config.room_size,
            "freenet seam: started (no lobby task)"
        );
        app.insert_resource(outbox);
        app.insert_resource(testing::FreenetSeam {
            heartbeat_targets: Mutex::new(target_rx),
            lobbies: lobby_tx,
            freenet_peers: peers_tx,
            me: task_override.id.clone(),
            lobby_key: config.game.to_string(),
            room_size: config.room_size,
            interval_between_heartbeats: config.lease.interval_between_heartbeats,
            last_publish_at: Mutex::new(None),
        });
        app.add_systems(Update, testing::bevy_systems::pump_freenet_seam);
        return;
    }
    let Some(endpoint) = app
        .world()
        .get_resource::<discovery::FreenetPort>()
        .copied()
    else {
        error!(target: "discovery", "discovery: FreenetPort missing, discovery disabled");
        return;
    };
    let (ready_tx, ready_rx) = tokio::sync::oneshot::channel();
    app.insert_resource(discovery::LocalPeerSender(Mutex::new(Some(ready_tx))));
    let config = (**plugin).clone();
    tokio::spawn(async move {
        config
            .run(endpoint, ready_rx, target_rx, lobby_tx, peers_tx)
            .await;
    });
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use super::spawn_lobby_task;
    use crate::discovery;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        let plugin = discovery::Plugin::new(discovery::Config::default());
        spawn_lobby_task(&plugin, &mut app);
        assert!(
            app.world()
                .get_resource::<discovery::LocalPeerSender>()
                .is_none(),
            "without FreenetPort the lobby task is not spawned"
        );
        assert!(
            app.world()
                .get_resource::<discovery::LobbyUpdateReceiver>()
                .is_some(),
            "channel resources are still created before the FreenetPort check"
        );
    }
}

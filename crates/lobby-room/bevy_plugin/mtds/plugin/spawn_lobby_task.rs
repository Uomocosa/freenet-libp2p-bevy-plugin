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
        if task_override.is_freenet_seam {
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
                me = %task_override.peer.id.as_str(),
                room_size = ?config.room_size,
                "freenet seam: started (no lobby task)"
            );
            app.insert_resource(outbox);
            app.insert_resource(testing::FreenetSeam {
                heartbeat_targets: Mutex::new(target_rx),
                lobbies: lobby_tx,
                freenet_peers: peers_tx,
                me: task_override.peer.id,
                lobby_key: config.game.to_string(),
                room_size: config.room_size,
                interval_between_heartbeats: config.lease.interval_between_heartbeats,
                last_publish_at: Mutex::new(None),
            });
            app.add_systems(Update, testing::bevy_systems::pump_freenet_seam);
            return;
        }
        let game = plugin.game.clone();
        let handle = task_override.spawn_fake_lobby_task(
            discovery::LobbyTaskChannels {
                heartbeat_targets: target_rx,
                lobbies: lobby_tx,
                freenet_peers: peers_tx,
            },
            game,
        );
        if let Some(mut handles) = app
            .world_mut()
            .get_resource_mut::<testing::FakeTaskHandles>()
        {
            handles.adopt(handle);
        }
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
    use std::collections::BTreeMap;

    use bevy::prelude::*;
    use lele_bevy_state_machine::Now;

    use super::spawn_lobby_task;
    use crate::discovery;
    use crate::identity;
    use crate::p2p;
    use crate::testing;
    use crate::time;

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

    #[test]
    fn freenet_seam_pumps_deltas_to_outbox_and_drains() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        let real_peer = identity::Peer {
            id: identity::PeerId::from("12D3KooWreal-peer"),
            addrs: vec![identity::PeerAddr::from("/ip4/127.0.0.1/tcp/9000")],
        };
        app.insert_resource(p2p::LocalPeer(Some(real_peer.clone())));
        app.insert_resource(discovery::LobbyTaskOverride {
            orchestrator_port: None,
            peer: identity::Peer {
                id: identity::PeerId::from("peer-a"),
                addrs: vec![identity::PeerAddr::from("/ip4/127.0.0.1/tcp/9000")],
            },
            is_freenet_seam: true,
        });
        let plugin = discovery::Plugin::new(discovery::Config::default());
        spawn_lobby_task(&plugin, &mut app);
        assert!(
            app.world()
                .get_resource::<testing::FreenetOutbox>()
                .is_some()
        );
        assert!(app.world().get_resource::<testing::FreenetSeam>().is_some());

        let target = discovery::state_machine::HeartbeatTarget {
            room: discovery::RoomName::from("room-a"),
            created_at: time::UnixTime::from_secs(10),
            addrs: vec![identity::PeerAddr::from("/ip4/127.0.0.1/tcp/9000")],
            display_name: identity::Username("alice".to_owned()),
            membership: discovery::RoomMembership::Occupant,
        };
        app.world()
            .resource::<discovery::HeartbeatTargetSender>()
            .send(vec![target])
            .expect("send target");
        app.update();

        let outbox = app.world().resource::<testing::FreenetOutbox>();
        let drained: Vec<testing::FreenetLobbyDelta> =
            outbox.lock().expect("lock").drain(..).collect();
        assert_eq!(drained.len(), 1);
        assert_eq!(drained[0].key, "test", "delta carries the app's lobby key");
        assert!(
            drained[0]
                .lobby
                .contains_key(&discovery::RoomName::from("room-a")),
            "delta contains the target room"
        );
        let room = drained[0]
            .lobby
            .get(&discovery::RoomName::from("room-a"))
            .expect("room-a");
        assert_eq!(
            room.members.get(&real_peer.id).map(|member| &member.peer),
            Some(&real_peer),
            "delta carries the real swarm peer so AddReachablePeer can seed Kademlia"
        );

        assert!(
            outbox.lock().expect("lock").drain(..).next().is_none(),
            "outbox drains"
        );
    }

    #[test]
    fn freenet_seam_deliver_makes_the_discovery_state_machine_see_the_lobby() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.insert_resource(p2p::Link::<u8>(Box::new(
            freenet_libp2p_bevy_core::testing::CaptureLink::default(),
        )));
        let frozen = time::UnixTime::from_secs(2_000_000_000);
        app.insert_resource(Now(frozen));
        app.add_systems(
            Last,
            p2p::bevy_systems::send_net_commands::<u8>.in_set(p2p::P2PSet::Send),
        );
        app.insert_resource(discovery::LobbyTaskOverride {
            orchestrator_port: None,
            peer: identity::Peer {
                id: identity::PeerId::from("peer-a"),
                addrs: Vec::new(),
            },
            is_freenet_seam: true,
        });
        let plugin = discovery::Plugin::new(discovery::Config::default());
        app.add_plugins(plugin);
        app.finish();
        app.cleanup();
        app.update();

        let room = discovery::RoomName::from("room-a");
        let lobby = discovery::Lobby::from([(
            room,
            discovery::Room {
                room_size: discovery::RoomSize::DEFAULT,
                created_at: time::UnixTime::from_secs(10),
                members: BTreeMap::from([(
                    identity::PeerId::from("peer-b"),
                    discovery::RoomMember {
                        peer: identity::Peer {
                            id: identity::PeerId::from("peer-b"),
                            addrs: Vec::new(),
                        },
                        updated_at: time::UnixTime::from_secs(20),
                        display_name: Some(identity::Username("bob".to_owned())),
                        membership: discovery::RoomMembership::Occupant,
                    },
                )]),
            },
        )]);

        let seam = app.world().resource::<testing::FreenetSeam>();
        seam.lobbies.send(lobby).expect("deliver lobby");
        app.update();

        let receiver = app.world().resource::<discovery::LobbyUpdateReceiver>();
        let is_drained = receiver
            .lock()
            .expect("lock")
            .as_mut()
            .expect("receiver present")
            .try_recv()
            .is_err();
        assert!(
            is_drained,
            "discovery drained the delivered lobby from the seam receiver"
        );
    }
}

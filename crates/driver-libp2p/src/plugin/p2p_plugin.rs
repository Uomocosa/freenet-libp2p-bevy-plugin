use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::App;
use derive_more::Deref;

use crate::plugin;
use crate::swarm;
use freenet_libp2p_bevy_core::p2p;

#[derive(Deref)]
pub struct P2PPlugin<Payload: p2p::traits::Message>(pub plugin::Config<Payload>);

#[rustfmt::skip]
impl<Payload: p2p::traits::Message> bevy::prelude::Plugin for P2PPlugin<Payload> {
    fn build(&self, app: &mut App) {
        if !app.world().contains_resource::<p2p::DriverOverride<Payload>>() {
            app.insert_resource(p2p::DriverOverride::<Payload>(Box::new(swarm::Libp2pDriver {
                config: swarm::RunnerConfig {
                    mode: self.mode,
                    mdns: self.mdns,
                    game: self.game.clone(),
                    gossipsub: self.gossipsub,
                },
                keypair: self.runner_keypair(),
            })));
        }
        app.add_plugins(p2p::NetPlugin::<Payload>::new(self.game.clone()));
    }
}

#[atomic_delegates]
impl<Payload: p2p::traits::Message> P2PPlugin<Payload> {}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::prelude::Messages;

    use super::P2PPlugin;
    use crate::plugin;
    use crate::testing as driver_testing;
    use freenet_libp2p_bevy_core::identity;
    use freenet_libp2p_bevy_core::p2p;
    use freenet_libp2p_bevy_core::testing;

    const SUBSCRIPTION_SETTLE: Duration = Duration::from_millis(500);
    const READY_TIMEOUT: Duration = Duration::from_secs(10);
    const ROOM_MESSAGE_TIMEOUT: Duration = Duration::from_secs(5);
    const HISTORY_EVENT_TIMEOUT: Duration = Duration::from_secs(15);

    #[tokio::test]
    async fn test_usage() {
        let mut app = testing::TestApp::new().with_plugin(P2PPlugin(plugin::Config::<
            testing::DummyMessage,
        >::new(
            plugin::TransportMode::Both,
            plugin::MdnsMode::Disabled,
        )));
        app.tick(1);
        assert!(
            app.world()
                .get_resource::<p2p::PendingEvents<testing::DummyMessage>>()
                .is_some()
        );
        assert!(
            app.world()
                .get_resource::<p2p::Link<testing::DummyMessage>>()
                .is_some()
        );
        assert!(
            app.world()
                .get_resource::<Messages<p2p::NetCommand>>()
                .is_some()
        );
        assert!(
            app.world()
                .get_resource::<Messages<p2p::NetEvent>>()
                .is_some()
        );
        assert!(app.world().get_resource::<p2p::LocalPeer>().is_some());
        assert!(app.world().get_resource::<p2p::ObservedAddr>().is_some());
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn transport_only_three_swarms_receive_a_room_payload_exactly_once_over_tcp() {
        let game = identity::GameId::from("game");
        let room = identity::ZoneName::from("room-a");
        let mut hub = driver_testing::network_node_with::<testing::DummyMessage>(
            &game,
            plugin::TransportMode::Tcp,
        );
        let mut left = driver_testing::network_node_with::<testing::DummyMessage>(
            &game,
            plugin::TransportMode::Tcp,
        );
        let mut right = driver_testing::network_node_with::<testing::DummyMessage>(
            &game,
            plugin::TransportMode::Tcp,
        );
        let is_room_message = |event: &p2p::Event<testing::DummyMessage>| matches!(event, p2p::Event::ZoneMessage { zone: seen, .. } if seen == &room);

        for node in [&mut hub, &mut left, &mut right] {
            node.commands
                .send(p2p::Command::Net(p2p::NetCommand::SubscribeZone {
                    zone: room.clone(),
                }))
                .unwrap();
        }

        let Some(p2p::Event::Net(p2p::NetEvent::Ready(hub_peer))) =
            testing::wait_for_message(&mut hub.events, READY_TIMEOUT, &testing::is_ready_event)
                .await
        else {
            panic!("hub did not become ready");
        };
        let Some(p2p::Event::Net(p2p::NetEvent::Ready(left_peer))) =
            testing::wait_for_message(&mut left.events, READY_TIMEOUT, &testing::is_ready_event)
                .await
        else {
            panic!("left did not become ready");
        };
        let Some(p2p::Event::Net(p2p::NetEvent::Ready(right_peer))) =
            testing::wait_for_message(&mut right.events, READY_TIMEOUT, &testing::is_ready_event)
                .await
        else {
            panic!("right did not become ready");
        };

        left.commands
            .send(p2p::Command::Net(p2p::NetCommand::Dial(testing::dialable(
                &hub_peer,
            ))))
            .unwrap();
        right
            .commands
            .send(p2p::Command::Net(p2p::NetCommand::Dial(testing::dialable(
                &hub_peer,
            ))))
            .unwrap();

        assert!(
            testing::wait_connected_to_all(
                &mut hub,
                &[left_peer.id.clone(), right_peer.id.clone()]
            )
            .await
        );
        assert!(
            testing::wait_connected_to_all(&mut left, std::slice::from_ref(&hub_peer.id)).await
        );
        assert!(
            testing::wait_connected_to_all(&mut right, std::slice::from_ref(&hub_peer.id)).await
        );

        tokio::time::sleep(SUBSCRIPTION_SETTLE).await;

        hub.commands
            .send(p2p::Command::PublishInJoinedZone {
                payload: testing::DummyMessage(42),
            })
            .unwrap();

        for node in [&mut left, &mut right] {
            let Some(event) =
                testing::wait_for_message(&mut node.events, ROOM_MESSAGE_TIMEOUT, &is_room_message)
                    .await
            else {
                panic!("room message did not arrive");
            };
            let p2p::Event::ZoneMessage {
                zone: seen,
                from,
                payload,
            } = event
            else {
                panic!("expected a room message");
            };
            assert_eq!(seen, room);
            assert_eq!(from, hub_peer.id);
            assert_eq!(payload, testing::DummyMessage(42));
            assert!(
                testing::wait_for_message(&mut node.events, SUBSCRIPTION_SETTLE, &is_room_message)
                    .await
                    .is_none()
            );
        }

        hub.handle.abort();
        left.handle.abort();
        right.handle.abort();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn transport_only_three_swarms_receive_a_room_payload_exactly_once_over_memory() {
        let game = identity::GameId::from("game");
        let room = identity::ZoneName::from("room-a");
        let mut hub = driver_testing::network_node_with::<testing::DummyMessage>(
            &game,
            plugin::TransportMode::Memory,
        );
        let mut left = driver_testing::network_node_with::<testing::DummyMessage>(
            &game,
            plugin::TransportMode::Memory,
        );
        let mut right = driver_testing::network_node_with::<testing::DummyMessage>(
            &game,
            plugin::TransportMode::Memory,
        );
        let is_room_message = |event: &p2p::Event<testing::DummyMessage>| matches!(event, p2p::Event::ZoneMessage { zone: seen, .. } if seen == &room);

        for node in [&mut hub, &mut left, &mut right] {
            node.commands
                .send(p2p::Command::Net(p2p::NetCommand::SubscribeZone {
                    zone: room.clone(),
                }))
                .unwrap();
        }

        let Some(p2p::Event::Net(p2p::NetEvent::Ready(hub_peer))) =
            testing::wait_for_message(&mut hub.events, READY_TIMEOUT, &testing::is_ready_event)
                .await
        else {
            panic!("hub did not become ready");
        };
        let Some(p2p::Event::Net(p2p::NetEvent::Ready(left_peer))) =
            testing::wait_for_message(&mut left.events, READY_TIMEOUT, &testing::is_ready_event)
                .await
        else {
            panic!("left did not become ready");
        };
        let Some(p2p::Event::Net(p2p::NetEvent::Ready(right_peer))) =
            testing::wait_for_message(&mut right.events, READY_TIMEOUT, &testing::is_ready_event)
                .await
        else {
            panic!("right did not become ready");
        };

        left.commands
            .send(p2p::Command::Net(p2p::NetCommand::Dial(testing::dialable(
                &hub_peer,
            ))))
            .unwrap();
        right
            .commands
            .send(p2p::Command::Net(p2p::NetCommand::Dial(testing::dialable(
                &hub_peer,
            ))))
            .unwrap();

        assert!(
            testing::wait_connected_to_all(
                &mut hub,
                &[left_peer.id.clone(), right_peer.id.clone()]
            )
            .await
        );
        assert!(
            testing::wait_connected_to_all(&mut left, std::slice::from_ref(&hub_peer.id)).await
        );
        assert!(
            testing::wait_connected_to_all(&mut right, std::slice::from_ref(&hub_peer.id)).await
        );

        tokio::time::sleep(SUBSCRIPTION_SETTLE).await;

        hub.commands
            .send(p2p::Command::PublishInJoinedZone {
                payload: testing::DummyMessage(42),
            })
            .unwrap();

        for node in [&mut left, &mut right] {
            let Some(event) =
                testing::wait_for_message(&mut node.events, ROOM_MESSAGE_TIMEOUT, &is_room_message)
                    .await
            else {
                panic!("room message did not arrive");
            };
            let p2p::Event::ZoneMessage {
                zone: seen,
                from,
                payload,
            } = event
            else {
                panic!("expected a room message");
            };
            assert_eq!(seen, room);
            assert_eq!(from, hub_peer.id);
            assert_eq!(payload, testing::DummyMessage(42));
            assert!(
                testing::wait_for_message(&mut node.events, SUBSCRIPTION_SETTLE, &is_room_message)
                    .await
                    .is_none()
            );
        }

        hub.handle.abort();
        left.handle.abort();
        right.handle.abort();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn kademlia_history_record_survives_its_writer_leaving() {
        let game = identity::GameId::from("game");
        let mut writer = driver_testing::network_node::<testing::DummyMessage>(&game);
        let mut middle = driver_testing::network_node::<testing::DummyMessage>(&game);
        let mut reader = driver_testing::network_node::<testing::DummyMessage>(&game);
        let Some(p2p::Event::Net(p2p::NetEvent::Ready(writer_peer))) =
            testing::wait_for_message(&mut writer.events, READY_TIMEOUT, &testing::is_ready_event)
                .await
        else {
            panic!("writer did not become ready");
        };
        let Some(p2p::Event::Net(p2p::NetEvent::Ready(middle_peer))) =
            testing::wait_for_message(&mut middle.events, READY_TIMEOUT, &testing::is_ready_event)
                .await
        else {
            panic!("middle did not become ready");
        };
        let middle_peer = testing::dialable(&middle_peer);
        let Some(p2p::Event::Net(p2p::NetEvent::Ready(reader_peer))) =
            testing::wait_for_message(&mut reader.events, READY_TIMEOUT, &testing::is_ready_event)
                .await
        else {
            panic!("reader did not become ready");
        };
        for node in [&writer, &reader] {
            let add = p2p::Command::Net(p2p::NetCommand::AddReachablePeer(middle_peer.clone()));
            let dial = p2p::Command::Net(p2p::NetCommand::Dial(middle_peer.clone()));
            node.commands.send(add).unwrap();
            node.commands.send(dial).unwrap();
        }
        assert!(
            testing::wait_connected_to_all(
                &mut middle,
                &[writer_peer.id.clone(), reader_peer.id.clone()]
            )
            .await
        );
        let manifest = testing::manifest("room-generation");
        let chunk = testing::history_chunk("room-generation", "hash", 0);
        let chunk_value: Vec<u8> = (0..60 * 1024).map(|i: u32| i.to_le_bytes()[0]).collect();
        let ttl = Duration::from_secs(90);
        for (id, value) in [(&manifest, vec![7, 7, 7]), (&chunk, chunk_value.clone())] {
            let command = p2p::Command::Net(p2p::NetCommand::PutHistoryRecord {
                id: id.clone(),
                value,
                ttl,
            });
            writer.commands.send(command).unwrap();
            let event = testing::wait_for_message(
                &mut writer.events,
                HISTORY_EVENT_TIMEOUT,
                &testing::is_history_event,
            )
            .await
            .and_then(testing::net_event)
            .expect("no history record event arrived");
            assert_eq!(event, p2p::NetEvent::HistoryRecordStored { id: id.clone() });
        }
        writer.handle.abort();
        for (id, value) in [(&manifest, vec![7, 7, 7]), (&chunk, chunk_value)] {
            let command = p2p::Command::Net(p2p::NetCommand::GetHistoryRecord { id: id.clone() });
            reader.commands.send(command).unwrap();
            let event = testing::wait_for_message(
                &mut reader.events,
                HISTORY_EVENT_TIMEOUT,
                &testing::is_history_event,
            )
            .await
            .and_then(testing::net_event)
            .expect("no history record event arrived");
            assert_eq!(
                event,
                p2p::NetEvent::HistoryRecordFound {
                    id: id.clone(),
                    value
                }
            );
        }
        let unknown = testing::manifest("nope");
        let command = p2p::Command::Net(p2p::NetCommand::GetHistoryRecord {
            id: unknown.clone(),
        });
        reader.commands.send(command).unwrap();
        let event = testing::wait_for_message(
            &mut reader.events,
            HISTORY_EVENT_TIMEOUT,
            &testing::is_history_event,
        )
        .await
        .and_then(testing::net_event)
        .expect("no history record event arrived");
        let not_found = p2p::NetEvent::HistoryRecordNotFound { id: unknown };
        assert_eq!(event, not_found);
        middle.handle.abort();
        reader.handle.abort();
    }
}

#[cfg(test)]
mod build_plugin_tests {
    use bevy::prelude::Plugin;

    use crate::plugin;
    use freenet_libp2p_bevy_core::p2p;

    use crate::swarm;
    use freenet_libp2p_bevy_core::testing;

    #[tokio::test]
    async fn test_usage() {
        let mut app = testing::TestApp::new();
        Plugin::build(
            &plugin::P2PPlugin(plugin::Config::<testing::DummyMessage>::new(
                plugin::TransportMode::Both,
                plugin::MdnsMode::Disabled,
            )),
            &mut app,
        );
        app.update();
        assert!(
            app.world()
                .get_resource::<p2p::PendingEvents<testing::DummyMessage>>()
                .is_some()
        );
        assert!(
            app.world()
                .get_resource::<p2p::Link<testing::DummyMessage>>()
                .is_some()
        );
    }

    #[cfg(feature = "testing")]
    #[tokio::test]
    async fn driver_override_routes_to_the_fake_swarm() {
        let mut app = testing::TestApp::new();
        app.insert_resource(testing::FakeTaskHandles::default());
        app.insert_resource(p2p::DriverOverride::<testing::DummyMessage>(Box::new(
            swarm::TaskOverride::<testing::DummyMessage> {
                orchestrator_port: 1,
                peer: testing::peer("peer", &[]),
                marker: std::marker::PhantomData,
            },
        )));
        Plugin::build(
            &plugin::P2PPlugin(plugin::Config::<testing::DummyMessage>::new(
                plugin::TransportMode::Both,
                plugin::MdnsMode::Disabled,
            )),
            &mut app,
        );
        assert!(
            app.world()
                .resource::<testing::FakeTaskHandles>()
                .swarm
                .is_some()
        );
    }
}

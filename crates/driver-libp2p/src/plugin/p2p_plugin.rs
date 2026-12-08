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
                    ready_debounce: self.ready_debounce,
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

    const READY_TIMEOUT: Duration = Duration::from_secs(10);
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
        driver_testing::three_swarms_receive_a_room_payload_exactly_once(
            plugin::TransportMode::Tcp,
        )
        .await
        .unwrap();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn transport_only_three_swarms_receive_a_room_payload_exactly_once_over_memory() {
        driver_testing::three_swarms_receive_a_room_payload_exactly_once(
            plugin::TransportMode::Memory,
        )
        .await
        .unwrap();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_spectator_sees_live_ops_and_the_count_round_trips_over_tcp() {
        driver_testing::a_spectator_sees_live_ops_and_the_count_round_trips(
            plugin::TransportMode::Tcp,
        )
        .unwrap();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_spectator_sees_live_ops_and_the_count_round_trips_over_memory() {
        driver_testing::a_spectator_sees_live_ops_and_the_count_round_trips(
            plugin::TransportMode::Memory,
        )
        .unwrap();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_partitioned_player_catches_up_after_heal_over_memory() {
        driver_testing::a_partitioned_player_catches_up_after_heal(plugin::TransportMode::Memory)
            .unwrap();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn eight_peers_author_two_actions_each_and_converge_over_memory() {
        driver_testing::eight_peers_author_two_actions_each_and_converge(
            plugin::TransportMode::Memory,
        )
        .unwrap();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn eight_peers_converge_to_same_joint_seed_via_oplog_over_memory() {
        driver_testing::eight_peers_converge_to_same_joint_seed_via_oplog(
            plugin::TransportMode::Memory,
        )
        .unwrap();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn three_peers_author_five_actions_each_and_converge_to_identical_log_over_memory() {
        driver_testing::three_peers_author_five_actions_each_and_converge_to_identical_log(
            plugin::TransportMode::Memory,
        )
        .unwrap();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn three_peers_converge_on_header_and_version_gate_rejects_mismatch_over_memory() {
        driver_testing::three_peers_converge_on_header_and_version_gate_rejects_mismatch(
            plugin::TransportMode::Memory,
        )
        .unwrap();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn partitioned_peer_catches_up_after_heal_via_anti_entropy_over_memory() {
        driver_testing::partitioned_peer_catches_up_after_heal_via_anti_entropy(
            plugin::TransportMode::Memory,
        )
        .unwrap();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn two_spectators_on_one_zone_are_counted_separately_over_memory() {
        driver_testing::two_spectators_on_one_zone_are_counted_separately(
            plugin::TransportMode::Memory,
        )
        .unwrap();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn two_spectators_on_one_zone_are_counted_separately_over_tcp() {
        driver_testing::two_spectators_on_one_zone_are_counted_separately(
            plugin::TransportMode::Tcp,
        )
        .unwrap();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_non_member_spectator_receives_zone_messages_until_stop_over_memory() {
        driver_testing::a_non_member_spectator_receives_zone_messages_until_stop(
            plugin::TransportMode::Memory,
        )
        .unwrap();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_non_member_spectator_receives_zone_messages_until_stop_over_tcp() {
        driver_testing::a_non_member_spectator_receives_zone_messages_until_stop(
            plugin::TransportMode::Tcp,
        )
        .unwrap();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_spectator_streams_one_zone_and_previews_another_at_once_over_memory() {
        driver_testing::a_spectator_streams_one_zone_and_previews_another_at_once(
            plugin::TransportMode::Memory,
        )
        .unwrap();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_spectator_streams_one_zone_and_previews_another_at_once_over_tcp() {
        driver_testing::a_spectator_streams_one_zone_and_previews_another_at_once(
            plugin::TransportMode::Tcp,
        )
        .unwrap();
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

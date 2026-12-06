use std::marker::PhantomData;

use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::*;

use crate::identity;
use crate::p2p;
use crate::replica_sync;

pub struct SyncPlugin<Replica: replica_sync::traits::ReplicatedState> {
    pub game: identity::GameId,
    pub anti_entropy: Option<replica_sync::AntiEntropyConfig>,
    pub history: Option<replica_sync::HistoryConfig>,
    pub marker: PhantomData<Replica>,
}

impl<Replica: replica_sync::traits::ReplicatedState> SyncPlugin<Replica> {
    #[must_use]
    pub fn new(game: identity::GameId) -> Self {
        Self {
            game,
            anti_entropy: Some(replica_sync::AntiEntropyConfig::default()),
            history: None,
            marker: PhantomData,
        }
    }
}

#[rustfmt::skip]
impl<Replica: replica_sync::traits::ReplicatedState> bevy::prelude::Plugin for SyncPlugin<Replica> {
    fn build(&self, app: &mut App) {
        app.init_resource::<Replica>();
        app.init_resource::<replica_sync::LamportClock>();
        app.init_resource::<replica_sync::PendingOps<Replica>>();
        app.init_resource::<replica_sync::bevy_systems::SyncState<Replica::Op>>();
        app.add_message::<replica_sync::ReplicaInputFromTimer<Replica::Op>>();
        app.add_message::<replica_sync::JoinFailure>();
        app.add_message::<p2p::Libp2pEvent>();
        app.init_resource::<p2p::LocalPeer>();
        if let Some(anti_entropy) = self.anti_entropy {
            app.insert_resource(replica_sync::AntiEntropyTimer(Timer::new(
                anti_entropy.interval,
                TimerMode::Repeating,
            )));
            app.world_mut()
                .resource_mut::<replica_sync::bevy_systems::SyncState<Replica::Op>>()
                .slice_anti_entropy
                .max_fetches_per_peer = anti_entropy.max_slice_fetches_per_peer;
            app.add_systems(
                Update,
                replica_sync::bevy_systems::publish_slice_content_hashes::<Replica>
                    .before(replica_sync::bevy_systems::drive::<Replica>),
            );
        }
        if let Some(history) = self.history {
            app.insert_resource(history);
            app.insert_resource(replica_sync::HistoryWriteTimer(Timer::new(
                history.write_interval,
                TimerMode::Repeating,
            )));
            {
                let mut sync_state = app
                    .world_mut()
                    .resource_mut::<replica_sync::bevy_systems::SyncState<Replica::Op>>();
                sync_state.kademlia_history.is_enabled = true;
                sync_state.kademlia_history.max_fetch_retries = history.max_fetch_retries;
                sync_state.kademlia_history.per_zone_bytes = history.per_zone_bytes;
                sync_state.kademlia_history.record_ttl = history.record_ttl;
            }
            app.add_systems(
                Update,
                replica_sync::bevy_systems::refresh_zone_history::<Replica>
                    .before(replica_sync::bevy_systems::drive::<Replica>),
            );
        }
        app.insert_resource(replica_sync::SyncGame(self.game.clone()));
        app.configure_sets(
            Update,
            replica_sync::ReplicaSyncSet::Input.before(replica_sync::ReplicaSyncSet::Drive),
        );
        app.add_systems(
            Update,
            (
                replica_sync::bevy_systems::drive::<Replica>.in_set(replica_sync::ReplicaSyncSet::Drive),
                replica_sync::bevy_systems::write_ops::<Replica>,
            ),
        );
    }
}

impl<Replica: replica_sync::traits::ReplicatedState> SyncPlugin<Replica> {
    #[must_use]
    pub const fn with_anti_entropy_config(
        mut self,
        anti_entropy: Option<replica_sync::AntiEntropyConfig>,
    ) -> Self {
        self.anti_entropy = anti_entropy;
        self
    }

    #[must_use]
    pub const fn with_history_config(
        mut self,
        history: Option<replica_sync::HistoryConfig>,
    ) -> Self {
        self.history = history;
        self
    }
}

#[atomic_delegates]
impl<Replica: replica_sync::traits::ReplicatedState> SyncPlugin<Replica> {}

// no test_usage necessary

#[cfg(test)]
mod build_plugin_tests {
    use bevy::prelude::*;

    use crate::identity;
    use crate::p2p;
    use crate::peers;
    use crate::plugin;
    use crate::replica_sync;
    use crate::testing;

    #[tokio::test]
    async fn test_usage() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(plugin::P2PPlugin(plugin::Config::<u8>::new(
            p2p::TransportMode::Both,
            p2p::MdnsMode::Disabled,
        )));
        app.add_plugins(
            replica_sync::SyncPlugin::<testing::KeyValueReplica>::new(identity::GameId::from(
                "test",
            ))
            .with_history_config(Some(replica_sync::HistoryConfig::default())),
        );
        app.update();
        assert!(
            app.world()
                .get_resource::<replica_sync::PendingOps<testing::KeyValueReplica>>()
                .is_some()
        );
        assert!(
            app.world()
                .get_resource::<testing::KeyValueReplica>()
                .is_some()
        );
        assert!(
            app.world()
                .get_resource::<replica_sync::HistoryConfig>()
                .is_some()
        );
        assert!(
            app.world()
                .get_resource::<Messages<p2p::Libp2pEvent>>()
                .is_some()
        );
        assert!(app.world().get_resource::<p2p::LocalPeer>().is_some());
    }

    #[test]
    fn sync_plugin_registers_messages_and_local_peer_without_p2p_plugin() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(replica_sync::SyncPlugin::<testing::KeyValueReplica>::new(
            identity::GameId::from("game"),
        ));
        assert!(
            app.world()
                .get_resource::<Messages<p2p::Libp2pEvent>>()
                .is_some()
        );
        assert!(app.world().get_resource::<p2p::LocalPeer>().is_some());
        assert!(
            app.world()
                .get_resource::<replica_sync::PendingOps<testing::KeyValueReplica>>()
                .is_some()
        );
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn drive_reads_libp2p_event_messages() {
        let game = identity::GameId::from("game");
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(plugin::P2PPlugin(
            plugin::Config::<u8>::new(p2p::TransportMode::Both, p2p::MdnsMode::Disabled)
                .with_game(game.clone()),
        ));
        app.add_plugins(replica_sync::SyncPlugin::<testing::KeyValueReplica>::new(
            game,
        ));
        let zone = identity::ZoneName::from("alpha");
        let prefix = p2p::HistoryKeyPrefix::from("prefix");
        let liveness = replica_sync::state_machine::ZoneLiveness {
            is_zone_still_listed: true,
            has_other_history_holders: false,
        };
        let zone_entity = app
            .world_mut()
            .spawn((zone.clone(), prefix.clone(), liveness))
            .id();
        app.world_mut().spawn((
            peers::Peer::from(identity::PeerId::from("me")),
            peers::Me,
            peers::InZone(zone_entity),
        ));
        {
            let mut state = app
                .world_mut()
                .resource_mut::<replica_sync::bevy_systems::SyncState<testing::KeyValueOp>>();
            state.zone = Some(zone.clone());
            state.phase = replica_sync::state_machine::Phase::FetchingSnapshotFromZoneMember;
            state.kademlia_history.prefix = Some(prefix);
            state.kademlia_history.liveness = liveness;
            state.member_snapshot.total_parts = 2;
            state.member_snapshot.current_source = Some(identity::PeerId::from("peer"));
        }
        app.world_mut()
            .write_message(p2p::Libp2pEvent::SnapshotPart {
                from: identity::PeerId::from("peer"),
                zone,
                part: 0,
                total: 2,
                data: vec![1, 2, 3],
            });
        app.update();
        let state = app
            .world()
            .resource::<replica_sync::bevy_systems::SyncState<testing::KeyValueOp>>();
        assert_eq!(
            state.member_snapshot.received_parts.get(&0).cloned(),
            Some(vec![1, 2, 3])
        );
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn write_ops_applies_pending_ops_to_the_replica() {
        let game = identity::GameId::from("game");
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(plugin::P2PPlugin(
            plugin::Config::<u8>::new(p2p::TransportMode::Both, p2p::MdnsMode::Disabled)
                .with_game(game.clone()),
        ));
        app.add_plugins(replica_sync::SyncPlugin::<testing::KeyValueReplica>::new(
            game,
        ));
        let zone_entity = app
            .world_mut()
            .spawn(identity::ZoneName::from("alpha"))
            .id();
        app.insert_resource(p2p::LocalPeer(Some(identity::Peer {
            id: identity::PeerId::from("me"),
            addrs: Vec::new(),
        })));
        app.world_mut().spawn((
            peers::Peer::from(identity::PeerId::from("me")),
            peers::Me,
            peers::InZone(zone_entity),
        ));
        app.world_mut()
            .resource_mut::<replica_sync::PendingOps<testing::KeyValueReplica>>()
            .ops
            .push(testing::KeyValueOp { key: 1, value: 2 });
        app.update();

        let applied = app
            .world()
            .resource::<testing::KeyValueReplica>()
            .applied
            .clone();
        assert_eq!(applied.len(), 1);
        assert_eq!(
            applied.first().map(|(_, op)| *op),
            Some(testing::KeyValueOp { key: 1, value: 2 })
        );
    }
}

#[cfg(test)]
mod partition_recovery_tests {
    use crate::replica_sync;
    use crate::testing;

    #[test]
    fn a_partitioned_player_catches_up_after_heal_on_the_sim() {
        let Some((mut net, a, b, _zone, _prefix)) = testing::sim_player_pair() else {
            panic!("sim_player_pair setup failed");
        };
        net.app_mut(&a.id)
            .expect("a")
            .world_mut()
            .resource_mut::<replica_sync::PendingOps<testing::KeyValueMap>>()
            .ops
            .push(testing::KeyValueOp { key: 1, value: 10 });
        let converged = net.run_until(200, |net| {
            net.app(&a.id)
                .and_then(|app| app.world().get_resource::<testing::KeyValueMap>())
                .is_some_and(|map| map.entries.get(&1) == Some(&10))
                && net
                    .app(&b.id)
                    .and_then(|app| app.world().get_resource::<testing::KeyValueMap>())
                    .is_some_and(|map| map.entries.get(&1) == Some(&10))
        });
        assert!(converged, "B did not receive initial op");

        net.router.links.partition(&a.id, &b.id);
        net.app_mut(&a.id)
            .expect("a")
            .world_mut()
            .resource_mut::<replica_sync::PendingOps<testing::KeyValueMap>>()
            .ops
            .push(testing::KeyValueOp { key: 2, value: 20 });
        let leaked = net.run_until(50, |net| {
            net.app(&b.id)
                .and_then(|app| app.world().get_resource::<testing::KeyValueMap>())
                .is_some_and(|map| map.entries.get(&2) == Some(&20))
        });
        assert!(!leaked, "B received key 2 while partitioned");

        net.router.links.heal(&a.id, &b.id);
        let recovered = net.run_until(2_000, |net| {
            net.app(&b.id)
                .and_then(|app| app.world().get_resource::<testing::KeyValueMap>())
                .is_some_and(|map| map.entries.get(&2) == Some(&20))
        });
        assert!(recovered, "B did not catch up after heal");

        let a_map = net
            .app(&a.id)
            .expect("a")
            .world()
            .resource::<testing::KeyValueMap>()
            .clone();
        let b_map = net
            .app(&b.id)
            .expect("b")
            .world()
            .resource::<testing::KeyValueMap>()
            .clone();
        assert_eq!(a_map, b_map);
    }
}

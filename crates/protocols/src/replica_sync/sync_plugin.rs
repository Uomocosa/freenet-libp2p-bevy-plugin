use std::marker::PhantomData;

use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::*;

use crate::replica_sync;
use vocabulary;

pub struct SyncPlugin<Replica: replica_sync::traits::ReplicatedState> {
    pub game: vocabulary::GameId,
    pub anti_entropy: Option<replica_sync::AntiEntropyConfig>,
    pub history: Option<replica_sync::HistoryConfig>,
    pub marker: PhantomData<Replica>,
}

impl<Replica: replica_sync::traits::ReplicatedState> SyncPlugin<Replica> {
    #[must_use]
    pub fn new(game: vocabulary::GameId) -> Self {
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
        app.add_message::<vocabulary::NetEvent>();
        app.init_resource::<vocabulary::LocalPeer>();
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

    use crate::p2p;
    use crate::peers;
    use crate::replica_sync;
    use crate::testing;
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(p2p::NetPlugin::<u8>::new(vocabulary::GameId::from("test")));
        app.add_plugins(
            replica_sync::SyncPlugin::<testing::KeyValueReplica>::new(vocabulary::GameId::from(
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
                .get_resource::<Messages<vocabulary::NetEvent>>()
                .is_some()
        );
        assert!(
            app.world()
                .get_resource::<vocabulary::LocalPeer>()
                .is_some()
        );
    }

    #[test]
    fn sync_plugin_registers_messages_and_local_peer_without_p2p_plugin() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(replica_sync::SyncPlugin::<testing::KeyValueReplica>::new(
            vocabulary::GameId::from("game"),
        ));
        assert!(
            app.world()
                .get_resource::<Messages<vocabulary::NetEvent>>()
                .is_some()
        );
        assert!(
            app.world()
                .get_resource::<vocabulary::LocalPeer>()
                .is_some()
        );
        assert!(
            app.world()
                .get_resource::<replica_sync::PendingOps<testing::KeyValueReplica>>()
                .is_some()
        );
    }

    #[test]
    fn drive_reads_net_event_messages() {
        let game = vocabulary::GameId::from("game");
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_message::<vocabulary::NetCommand>();
        app.add_plugins(replica_sync::SyncPlugin::<testing::KeyValueReplica>::new(
            game,
        ));
        let zone = vocabulary::ZoneName::from("alpha");
        let prefix = vocabulary::HistoryKeyPrefix::from("prefix");
        let liveness = vocabulary::ZoneLiveness {
            is_zone_still_listed: true,
            has_other_history_holders: false,
        };
        let zone_entity = app
            .world_mut()
            .spawn((zone.clone(), prefix.clone(), liveness))
            .id();
        app.world_mut().spawn((
            peers::Peer::from(vocabulary::PeerId::from("me")),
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
            state.member_snapshot.current_source = Some(vocabulary::PeerId::from("peer"));
        }
        app.world_mut()
            .write_message(vocabulary::NetEvent::Replica {
                from: vocabulary::PeerId::from("peer"),
                zone,
                data: vec![1, 2, 3],
            });
        app.update();
        let state = app
            .world()
            .resource::<replica_sync::bevy_systems::SyncState<testing::KeyValueOp>>();
        assert_eq!(state.phase, replica_sync::state_machine::Phase::Ready);
    }

    #[test]
    fn write_ops_applies_pending_ops_to_the_replica() {
        let game = vocabulary::GameId::from("game");
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_message::<vocabulary::NetCommand>();
        app.add_plugins(replica_sync::SyncPlugin::<testing::KeyValueReplica>::new(
            game,
        ));
        let zone_entity = app
            .world_mut()
            .spawn(vocabulary::ZoneName::from("alpha"))
            .id();
        app.insert_resource(vocabulary::LocalPeer(Some(vocabulary::Peer {
            id: vocabulary::PeerId::from("me"),
            addrs: Vec::new(),
        })));
        app.world_mut().spawn((
            peers::Peer::from(vocabulary::PeerId::from("me")),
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

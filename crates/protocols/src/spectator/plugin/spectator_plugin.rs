use std::marker::PhantomData;

use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::*;
use lele_bevy_state_machine::Now;

use crate::p2p;
use crate::replica_sync;
use crate::spectator;
use crate::time;
use vocabulary;

pub struct SpectatorPlugin<S: replica_sync::traits::ReplicatedState> {
    pub game: vocabulary::GameId,
    pub marker: PhantomData<S>,
}

impl<S: replica_sync::traits::ReplicatedState> SpectatorPlugin<S> {
    #[must_use]
    pub const fn new(game: vocabulary::GameId) -> Self {
        Self {
            game,
            marker: PhantomData,
        }
    }
}

#[rustfmt::skip]
impl<S: replica_sync::traits::ReplicatedState> bevy::prelude::Plugin for SpectatorPlugin<S> {
    fn build(&self, app: &mut App) {
        app.add_message::<vocabulary::NetEvent>();
        app.add_message::<p2p::NetCommand>();
        app.add_message::<spectator::SpectateCommand>();
        if !app.world().contains_resource::<Now<time::UnixTime>>() {
            app.insert_resource(Now(time::UnixTime::now()));
            #[cfg(feature = "testing")]
            app.add_systems(
                First,
                lele_bevy_state_machine::bevy_systems::refresh_now::<time::UnixTime>.run_if(
                    not(resource_exists::<
                        lele_bevy_state_machine::testing::FrozenClock,
                    >),
                ),
            );
            #[cfg(not(feature = "testing"))]
            app.add_systems(
                First,
                lele_bevy_state_machine::bevy_systems::refresh_now::<time::UnixTime>,
            );
        }
        app.insert_resource(spectator::SpectatorGame(self.game.clone()));
        app.insert_resource(spectator::Machine::<S::Op>::new(self.game.clone()));
        app.insert_resource(spectator::SpectatorInputs::<S::Op, Vec<u8>>(Vec::new()));
        app.init_resource::<spectator::HistoryBootstrap<Vec<u8>>>();
        app.init_resource::<spectator::SpectatorCount>();
        app.add_systems(
            Update,
            (
                spectator::bevy_systems::sync_local_peer::<S>,
                spectator::bevy_systems::manage_spectated::<S>,
                spectator::bevy_systems::route_spectate_commands::<S>,
                spectator::bevy_systems::route_topic_messages::<S>,
                spectator::bevy_systems::count_spectators::<S>,
                spectator::bevy_systems::drive::<S>,
            )
                .chain()
                .in_set(replica_sync::ReplicaSyncSet::Drive),
        );
    }
}

#[atomic_delegates]
impl<S: replica_sync::traits::ReplicatedState> SpectatorPlugin<S> {}

#[cfg(test)]
mod tests {
    use super::SpectatorPlugin;
    use crate::p2p;
    use crate::spectator;
    use crate::testing;
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut app = testing::TestApp::new()
            .with_plugin(p2p::NetPlugin::<u8>::new(vocabulary::GameId::from("test")));
        app.add_plugins(SpectatorPlugin::<testing::FakeReplica<u8, u8>>::new(
            vocabulary::GameId::from("test"),
        ));
        app.update();
        assert!(
            app.world()
                .get_resource::<spectator::Machine<u8>>()
                .is_some()
        );
        assert!(
            app.world()
                .get_resource::<spectator::SpectatorCount>()
                .is_some()
        );
    }
}

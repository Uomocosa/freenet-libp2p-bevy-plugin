use std::marker::PhantomData;

use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::App;

use crate::plugin;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;
use freenet_libp2p_bevy_core::testing as core_testing;

pub struct Swarms<Payload: p2p::traits::Message = core_testing::DummyMessage> {
    pub apps: Vec<core_testing::TestApp>,
    pub game: identity::GameId,
    pub peers: Vec<Option<identity::Peer>>,
    pub keypairs: Vec<libp2p::identity::Keypair>,
    pub marker: PhantomData<Payload>,
}

impl<Payload: p2p::traits::Message> Swarms<Payload> {
    #[must_use]
    pub fn new(
        game: &identity::GameId,
        count: usize,
        mode: plugin::TransportMode,
        mut extra: impl FnMut(usize, &mut App),
    ) -> Self {
        tracing_subscriber::fmt()
            .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
            .with_test_writer()
            .try_init()
            .ok();
        let mut apps = Vec::with_capacity(count);
        let mut keypairs = Vec::with_capacity(count);
        for index in 0..count {
            let keypair = libp2p::identity::Keypair::generate_ed25519();
            let mut app = core_testing::TestApp::new();
            app.add_plugins(plugin::P2PPlugin(
                plugin::Config::<Payload>::new(mode, plugin::MdnsMode::Disabled)
                    .with_game(game.clone())
                    .with_gossipsub(plugin::GossipsubConfig {
                        heartbeat: std::time::Duration::from_millis(10),
                        ..plugin::GossipsubConfig::default()
                    })
                    .with_ready_debounce(std::time::Duration::from_millis(10))
                    .with_keypair(plugin::SavedKeypair::from(keypair.clone())),
            ));
            extra(index, &mut app);
            app.update();
            apps.push(app);
            keypairs.push(keypair);
        }
        tracing::debug!(
            stage = "new",
            peer_count = count,
            ?mode,
            "prepared real swarms"
        );
        Self {
            apps,
            game: game.clone(),
            peers: vec![None; count],
            keypairs,
            marker: PhantomData,
        }
    }
}

#[atomic_delegates]
impl<Payload: p2p::traits::Message> Swarms<Payload> {
    pub fn ready(&mut self) -> Result<&mut Self, String> {}
    pub fn dial(&mut self, from: usize, to: usize) -> Result<&mut Self, String> {}
    pub fn full_mesh(&mut self) -> Result<&mut Self, String> {}
    pub fn join_all(&mut self, zone: &identity::ZoneName) -> p2p::HistoryKeyPrefix {}
    pub fn update_all(&mut self) {}
    pub fn run_until(
        &mut self,
        stage: &str,
        rounds: usize,
        done: impl FnMut(&mut Self) -> bool,
    ) -> Result<(), String> {
    }
    pub fn app(&self, index: usize) -> Result<&App, String> {}
    pub fn app_mut(&mut self, index: usize) -> Result<&mut App, String> {}
    pub fn peer(&self, index: usize) -> Result<&identity::Peer, String> {}
    pub fn keypair(&self, index: usize) -> Result<&libp2p::identity::Keypair, String> {}
    pub fn block(&mut self, a: usize, b: usize) -> Result<&mut Self, String> {}
    pub fn heal(&mut self, a: usize, b: usize) -> Result<&mut Self, String> {}
}

#[cfg(test)]
mod tests {
    use crate::plugin;
    use freenet_libp2p_bevy_core::identity;
    use freenet_libp2p_bevy_core::testing as core_testing;

    use super::Swarms;

    #[test]
    fn test_usage() {
        let game = identity::GameId::from("game");
        let swarms = Swarms::<core_testing::DummyMessage>::new(
            &game,
            0,
            plugin::TransportMode::Memory,
            |_, _| {},
        );
        assert!(swarms.apps.is_empty());
        assert!(swarms.app(0).is_err());
        assert!(swarms.peer(0).is_err());
        assert!(swarms.keypair(0).is_err());
        assert_eq!(swarms.game, game);
    }
}

use std::marker::PhantomData;
use std::time::Duration;

use crate::plugin;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;

pub struct Config<Payload: p2p::traits::Message> {
    pub mode: plugin::TransportMode,
    pub mdns: plugin::MdnsMode,
    pub game: identity::GameId,
    pub gossipsub: plugin::GossipsubConfig,
    pub ready_debounce: Duration,
    pub keypair: Option<plugin::SavedKeypair>,
    pub marker: PhantomData<Payload>,
}

impl<Payload: p2p::traits::Message> Config<Payload> {
    #[must_use]
    pub fn new(mode: plugin::TransportMode, mdns: plugin::MdnsMode) -> Self {
        Self {
            mode,
            mdns,
            game: identity::GameId::from("test"),
            gossipsub: plugin::GossipsubConfig::default(),
            ready_debounce: Duration::from_millis(250),
            keypair: None,
            marker: PhantomData,
        }
    }

    #[must_use]
    pub fn with_game(mut self, game: identity::GameId) -> Self {
        self.game = game;
        self
    }

    #[must_use]
    pub const fn with_gossipsub(mut self, gossipsub: plugin::GossipsubConfig) -> Self {
        self.gossipsub = gossipsub;
        self
    }

    #[must_use]
    pub const fn with_ready_debounce(mut self, ready_debounce: Duration) -> Self {
        self.ready_debounce = ready_debounce;
        self
    }

    #[must_use]
    pub fn with_keypair(mut self, keypair: plugin::SavedKeypair) -> Self {
        self.keypair = Some(keypair);
        self
    }
}

#[rustfmt::skip]
impl<Payload: p2p::traits::Message> Config<Payload> {
    pub(crate) fn runner_keypair(&self) -> libp2p::identity::Keypair { plugin::SavedKeypair::or_generated(self.keypair.as_ref()) }
}

#[cfg(test)]
mod tests {
    use freenet_libp2p_bevy_core::identity;

    use freenet_libp2p_bevy_core::testing as core_testing;

    use super::Config;
    use crate::plugin;

    #[test]
    fn test_usage() {
        let config = Config::<core_testing::DummyMessage>::new(
            plugin::TransportMode::Both,
            plugin::MdnsMode::Disabled,
        )
        .with_game(identity::GameId::from("test"));
        assert!(config.keypair.is_none());
        let unset_peer_id = config.runner_keypair().public().to_peer_id();
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("id.identity");
        let saved = plugin::SavedKeypair::try_from(path.as_path()).expect("saved");
        let expected = saved.public().to_peer_id();
        assert_ne!(unset_peer_id, expected);
        let configured = config.with_keypair(saved);
        assert_eq!(configured.runner_keypair().public().to_peer_id(), expected);
    }

    #[test]
    fn configs_without_keypair_produce_fresh_keys() {
        let first = Config::<core_testing::DummyMessage>::new(
            plugin::TransportMode::Both,
            plugin::MdnsMode::Disabled,
        )
        .runner_keypair();
        let second = Config::<core_testing::DummyMessage>::new(
            plugin::TransportMode::Both,
            plugin::MdnsMode::Disabled,
        )
        .runner_keypair();
        assert_ne!(first.public().to_peer_id(), second.public().to_peer_id());
    }
}

use std::collections::BTreeMap;

use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::App;

use crate::identity;
use crate::p2p;
use crate::testing;
use crate::time;

pub struct Net<Payload: p2p::traits::Message> {
    pub router: testing::sim::Router,
    pub peers: BTreeMap<identity::PeerId, testing::sim::NetPeer<Payload>>,
    pub step: u64,
    pub clock: time::UnixTime,
    pub step_millis: u64,
}

impl<Payload: p2p::traits::Message> Net<Payload> {
    #[must_use]
    pub fn new(game: identity::GameId) -> Self {
        Self {
            router: testing::sim::Router::new(game),
            peers: BTreeMap::new(),
            step: 0,
            clock: time::UnixTime::from_secs(1_000_000),
            step_millis: 100,
        }
    }
}

#[atomic_delegates]
impl<Payload: p2p::traits::Message> Net<Payload> {
    pub fn add_peer_with(
        &mut self,
        peer: identity::Peer,
        app: App,
        extra_plugins: impl FnOnce(&mut App),
    ) {
    }
    pub fn step(&mut self) {}
    #[must_use]
    pub fn run_until(&mut self, max_steps: u64, done: impl FnMut(&mut Self) -> bool) -> bool {}
}

impl<Payload: p2p::traits::Message> Net<Payload> {
    #[must_use]
    pub const fn with_step_millis(mut self, step_millis: u64) -> Self {
        self.step_millis = step_millis;
        self
    }
}

#[rustfmt::skip]
impl<Payload: p2p::traits::Message> Net<Payload> {
    pub fn add_peer(&mut self, peer: identity::Peer, app: App) { self.add_peer_with(peer, app, |_| {}); }
    #[must_use]
    pub fn app(&self, peer: &identity::PeerId) -> Option<&App> { self.peers.get(peer).map(|entry| &entry.app) }
    pub fn app_mut(&mut self, peer: &identity::PeerId) -> Option<&mut App> { self.peers.get_mut(peer).map(|entry| &mut entry.app) }
    #[must_use]
    pub fn is_connected(&self, a: &identity::PeerId, b: &identity::PeerId) -> bool { self.router.router.is_connected(a, b) }
}

impl From<testing::TestApp> for App {
    fn from(mut test_app: testing::TestApp) -> Self {
        std::mem::take(&mut *test_app)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use lele_bevy_state_machine::Now;

    use super::Net;
    use crate::identity;
    use crate::p2p;
    use crate::testing;
    use crate::time;

    #[test]
    fn test_usage() {
        let zone = identity::ZoneName::from("zone-a");
        let mut net = Net::<testing::DummyMessage>::new(identity::GameId::from("game"));
        let a = testing::peer("a", &[]);
        let b = testing::peer("b", &[]);
        net.add_peer(a.clone(), testing::TestApp::new().into());
        net.add_peer(b.clone(), testing::TestApp::new().into());
        assert!(net.run_until(5, |net| {
            testing::ready_peer(net.app(&a.id).expect("a")).is_some()
                && testing::ready_peer(net.app(&b.id).expect("b")).is_some()
        }));
        for peer in [&a, &b] {
            assert_eq!(
                net.app(&peer.id)
                    .expect("app")
                    .world()
                    .resource::<p2p::LocalPeer>()
                    .as_ref()
                    .map(|me| &me.id),
                Some(&peer.id)
            );
        }
        for peer in [&a, &b] {
            let app = net.app_mut(&peer.id).expect("app");
            testing::join_player(app, &zone, &p2p::HistoryKeyPrefix::from("prefix"));
            app.world_mut()
                .resource_mut::<p2p::Link<testing::DummyMessage>>()
                .send(p2p::Command::Net(p2p::NetCommand::SubscribeZone {
                    zone: zone.clone(),
                }));
        }
        net.app_mut(&a.id)
            .expect("a")
            .world_mut()
            .resource_mut::<p2p::Link<testing::DummyMessage>>()
            .send(p2p::Command::Net(p2p::NetCommand::Dial(b.clone())));
        assert!(net.run_until(10, |net| net.router.router.joined_zones.len() == 2));
        net.app_mut(&a.id)
            .expect("a")
            .world_mut()
            .resource_mut::<p2p::Link<testing::DummyMessage>>()
            .send(p2p::Command::PublishInJoinedZone {
                payload: testing::DummyMessage(42),
            });
        assert!(net.run_until(
            50,
            |net| testing::zone_message_count::<testing::DummyMessage>(
                net.app(&b.id).expect("b"),
                &zone
            ) > 0
        ));
    }

    #[test]
    fn is_connected_reports_router_links() {
        let mut net = Net::<testing::DummyMessage>::new(identity::GameId::from("game"));
        let a = testing::peer("a", &[]);
        let b = testing::peer("b", &[]);
        net.add_peer(a.clone(), testing::TestApp::new().into());
        net.add_peer(b.clone(), testing::TestApp::new().into());
        assert!(!net.is_connected(&a.id, &b.id));
        net.router
            .router
            .connected_peers
            .entry(a.id.clone())
            .or_default()
            .insert(b.id.clone());
        assert!(net.is_connected(&a.id, &b.id));
    }

    #[test]
    fn a_partitioned_link_drops_gossip_until_it_is_healed() {
        let zone = identity::ZoneName::from("zone-a");
        let mut net = Net::<testing::DummyMessage>::new(identity::GameId::from("game"));
        let a = testing::peer("a", &[]);
        let b = testing::peer("b", &[]);
        net.add_peer(a.clone(), testing::TestApp::new().into());
        net.add_peer(b.clone(), testing::TestApp::new().into());
        assert!(net.run_until(5, |net| {
            testing::ready_peer(net.app(&a.id).expect("a")).is_some()
                && testing::ready_peer(net.app(&b.id).expect("b")).is_some()
        }));
        for peer in [&a, &b] {
            let app = net.app_mut(&peer.id).expect("app");
            testing::join_player(app, &zone, &p2p::HistoryKeyPrefix::from("prefix"));
            app.world_mut()
                .resource_mut::<p2p::Link<testing::DummyMessage>>()
                .send(p2p::Command::Net(p2p::NetCommand::SubscribeZone {
                    zone: zone.clone(),
                }));
        }
        net.app_mut(&a.id)
            .expect("a")
            .world_mut()
            .resource_mut::<p2p::Link<testing::DummyMessage>>()
            .send(p2p::Command::Net(p2p::NetCommand::Dial(b.clone())));
        assert!(net.run_until(10, |net| net.router.router.joined_zones.len() == 2));
        net.router.links.partition(&a.id, &b.id);
        net.app_mut(&a.id)
            .expect("a")
            .world_mut()
            .resource_mut::<p2p::Link<testing::DummyMessage>>()
            .send(p2p::Command::PublishInJoinedZone {
                payload: testing::DummyMessage(42),
            });
        assert!(!net.run_until(
            50,
            |net| testing::zone_message_count::<testing::DummyMessage>(
                net.app(&b.id).expect("b"),
                &zone
            ) > 0
        ));
        net.router.links.heal(&a.id, &b.id);
        net.app_mut(&a.id)
            .expect("a")
            .world_mut()
            .resource_mut::<p2p::Link<testing::DummyMessage>>()
            .send(p2p::Command::PublishInJoinedZone {
                payload: testing::DummyMessage(43),
            });
        assert!(net.run_until(
            50,
            |net| testing::zone_message_count::<testing::DummyMessage>(
                net.app(&b.id).expect("b"),
                &zone
            ) > 0
        ));
    }

    #[test]
    fn steps_advance_every_apps_clock_by_the_step_duration() {
        let mut net =
            Net::<testing::DummyMessage>::new(identity::GameId::from("game")).with_step_millis(250);
        let a = testing::peer("a", &[]);
        let b = testing::peer("b", &[]);
        net.add_peer(a.clone(), testing::TestApp::new().into());
        net.add_peer(b.clone(), testing::TestApp::new().into());
        let start = net.clock;
        assert!(!net.run_until(4, |_| false));
        let expected = start.saturating_add(Duration::from_millis(1_000));
        for peer in [&a, &b] {
            assert_eq!(
                **net
                    .app(&peer.id)
                    .expect("app")
                    .world()
                    .resource::<Now<time::UnixTime>>(),
                expected
            );
        }
    }
}

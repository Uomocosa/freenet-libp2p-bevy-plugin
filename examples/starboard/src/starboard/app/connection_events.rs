use bevy::ecs::message::MessageCursor;
use bevy::prelude::{App, Messages};

use crate::starboard::app::test_harness::{MAX_ROUNDS, SETTLE};
use derive_more::{Deref, DerefMut};
use freenet_libp2p_bevy_plugin::{identity, p2p};

#[derive(Deref, DerefMut)]
pub struct ConnectionEvents(pub MessageCursor<p2p::Libp2pEvent>);

impl ConnectionEvents {
    pub(crate) fn wait_connected(&mut self, app: &mut App, peer: &identity::PeerId) {
        for _ in 0..MAX_ROUNDS {
            app.update();
            let messages = app.world().resource::<Messages<p2p::Libp2pEvent>>();
            for event in self.read(messages) {
                if let p2p::Libp2pEvent::PeerConnected(id) = event
                    && id == peer
                {
                    return;
                }
            }
            std::thread::sleep(SETTLE);
        }
        panic!("peer never connected");
    }
}

// no test_usage necessary

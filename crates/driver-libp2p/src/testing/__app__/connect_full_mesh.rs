use std::time::Duration;

use bevy::ecs::message::MessageCursor;
use bevy::prelude::Messages;

use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;
use freenet_libp2p_bevy_core::testing as core_testing;

const CONNECT_ROUNDS: usize = 800;
const SETTLE: Duration = Duration::from_millis(25);

#[rustfmt::skip]
pub fn connect_full_mesh(
    apps: &mut [core_testing::TestApp],
    dialable_peers: &[identity::Peer],
) -> Result<(), String> {
    let peer_count = apps.len();
    for left in 0..peer_count {
        for right in left.saturating_add(1)..peer_count {
            let Some(right_peer) = dialable_peers.get(right).cloned() else { return Err("missing peer".to_owned()); };
            let Some(left_peer) = dialable_peers.get(left).cloned() else { return Err("missing peer".to_owned()); };
            if let Some(app) = apps.get_mut(left) {
                let mut link = app.world_mut().resource_mut::<p2p::Link<core_testing::DummyMessage>>();
                link.send(p2p::Command::Net(p2p::NetCommand::AddReachablePeer(right_peer.clone())));
                link.send(p2p::Command::Net(p2p::NetCommand::Dial(right_peer)));
            }
            if let Some(app) = apps.get_mut(right) {
                app.world_mut().resource_mut::<p2p::Link<core_testing::DummyMessage>>().send(p2p::Command::Net(p2p::NetCommand::AddReachablePeer(left_peer)));
            }
        }
    }
    let mut cursors: Vec<MessageCursor<p2p::NetEvent>> = apps.iter().map(|app| app.world().resource::<Messages<p2p::NetEvent>>().get_cursor()).collect();
    let mut connected = vec![vec![false; peer_count]; peer_count];
    for (index, row) in connected.iter_mut().enumerate() { if let Some(slot) = row.get_mut(index) { *slot = true; } }
    for _ in 0..CONNECT_ROUNDS {
        for app in apps.iter_mut() { app.update(); }
        for left in 0..peer_count {
            let Some(cursor) = cursors.get_mut(left) else { continue; };
            let Some(app) = apps.get(left) else { continue; };
            let events: Vec<p2p::NetEvent> = cursor.read(app.world().resource::<Messages<p2p::NetEvent>>()).cloned().collect();
            for event in events {
                if let p2p::NetEvent::PeerConnected(peer) = event {
                    for (right, dialable) in dialable_peers.iter().enumerate() {
                        if dialable.id == peer {
                            if let Some(row) = connected.get_mut(left) && let Some(slot) = row.get_mut(right) { *slot = true; }
                            if let Some(row) = connected.get_mut(right) && let Some(slot) = row.get_mut(left) { *slot = true; }
                        }
                    }
                }
            }
        }
        if connected.iter().all(|row| row.iter().all(|v| *v)) { return Ok(()); }
        std::thread::sleep(SETTLE);
    }
    if connected.iter().all(|row| row.iter().all(|v| *v)) { Ok(()) } else { Err("peers did not fully connect".to_owned()) }
}

// no test_usage necessary

use std::time::Duration;

use bevy::ecs::message::MessageCursor;
use bevy::prelude::Messages;

use crate::testing;
use leyline_protocols::p2p;
use vocabulary;

const CONNECT_ROUNDS: usize = 800;
const SETTLE: Duration = Duration::from_millis(5);

pub fn full_mesh<Payload: vocabulary::GamePayload>(
    swarms: &mut testing::Swarms<Payload>,
) -> Result<&mut testing::Swarms<Payload>, String> {
    let peer_count = swarms.apps.len();
    let mut peers: Vec<vocabulary::Peer> = Vec::with_capacity(peer_count);
    for peer_index in 0..peer_count {
        peers.push(swarms.peer(peer_index)?.clone());
    }
    {
        let testing::Swarms { apps, .. } = &mut *swarms;
        for left in 0..peer_count {
            let Some(left_peer) = peers.get(left).cloned() else {
                return Err(format!("peer index {left} is out of range"));
            };
            for right in left.saturating_add(1)..peer_count {
                let Some(right_peer) = peers.get(right).cloned() else {
                    return Err(format!("peer index {right} is out of range"));
                };
                if let Some(app) = apps.get_mut(left) {
                    app.world_mut()
                        .resource_mut::<vocabulary::EngineMailbox<Payload>>()
                        .send(vocabulary::Outgoing::Net(
                            p2p::NetCommand::AddReachablePeer(right_peer.clone()),
                        ));
                    app.world_mut()
                        .resource_mut::<vocabulary::EngineMailbox<Payload>>()
                        .send(vocabulary::Outgoing::Net(p2p::NetCommand::Dial(
                            right_peer.clone(),
                        )));
                }
                if let Some(app) = apps.get_mut(right) {
                    app.world_mut()
                        .resource_mut::<vocabulary::EngineMailbox<Payload>>()
                        .send(vocabulary::Outgoing::Net(
                            p2p::NetCommand::AddReachablePeer(left_peer.clone()),
                        ));
                }
            }
        }
    }
    let mut cursors: Vec<MessageCursor<vocabulary::NetEvent>> = swarms
        .apps
        .iter()
        .map(|app| {
            app.world()
                .resource::<Messages<vocabulary::NetEvent>>()
                .get_cursor()
        })
        .collect();
    let mut is_connected = vec![vec![false; peer_count]; peer_count];
    for index in 0..peer_count {
        if let Some(row) = is_connected.get_mut(index)
            && let Some(slot) = row.get_mut(index)
        {
            *slot = true;
        }
    }
    for round in 0..CONNECT_ROUNDS {
        swarms.update_all();
        for (left, cursor) in cursors.iter_mut().enumerate() {
            let Some(app) = swarms.apps.get(left) else {
                continue;
            };
            let events: Vec<vocabulary::NetEvent> = cursor
                .read(app.world().resource::<Messages<vocabulary::NetEvent>>())
                .cloned()
                .collect();
            for event in events {
                if let vocabulary::NetEvent::PeerConnected(peer) = event {
                    for (right, dialable) in peers.iter().enumerate() {
                        if dialable.id == peer {
                            if let Some(row) = is_connected.get_mut(left)
                                && let Some(slot) = row.get_mut(right)
                            {
                                *slot = true;
                            }
                            if let Some(row) = is_connected.get_mut(right)
                                && let Some(slot) = row.get_mut(left)
                            {
                                *slot = true;
                            }
                        }
                    }
                }
            }
        }
        if is_connected
            .iter()
            .all(|row| row.iter().all(|connected| *connected))
        {
            tracing::debug!(
                stage = "full_mesh",
                round,
                peer_count,
                "every pair connected"
            );
            return Ok(swarms);
        }
        std::thread::sleep(SETTLE);
    }
    Err(format!("full_mesh timed out after {CONNECT_ROUNDS} rounds"))
}

// no test_usage necessary

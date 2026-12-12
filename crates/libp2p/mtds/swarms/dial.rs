use std::time::Duration;

use bevy::ecs::message::MessageCursor;
use bevy::prelude::Messages;

use crate::testing;
use vocabulary;

const CONNECT_ROUNDS: usize = 800;
const SETTLE: Duration = Duration::from_millis(5);

pub fn dial<Payload: vocabulary::GamePayload>(
    swarms: &mut testing::Swarms<Payload>,
    from: usize,
    to: usize,
) -> Result<&mut testing::Swarms<Payload>, String> {
    let from_peer = swarms.peer(from)?.clone();
    let to_peer = swarms.peer(to)?.clone();
    {
        let testing::Swarms { apps, .. } = &mut *swarms;
        let Some(from_app) = apps.get_mut(from) else {
            return Err(format!("peer index {from} is out of range"));
        };
        from_app
            .world_mut()
            .resource_mut::<vocabulary::EngineMailbox<Payload>>()
            .send(vocabulary::Outgoing::Net(
                vocabulary::NetCommand::AddReachablePeer(to_peer.clone()),
            ));
        from_app
            .world_mut()
            .resource_mut::<vocabulary::EngineMailbox<Payload>>()
            .send(vocabulary::Outgoing::Net(vocabulary::NetCommand::Dial(
                to_peer.clone(),
            )));
        let Some(to_app) = apps.get_mut(to) else {
            return Err(format!("peer index {to} is out of range"));
        };
        to_app
            .world_mut()
            .resource_mut::<vocabulary::EngineMailbox<Payload>>()
            .send(vocabulary::Outgoing::Net(
                vocabulary::NetCommand::AddReachablePeer(from_peer.clone()),
            ));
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
    let mut from_is_connected = false;
    let mut to_is_connected = false;
    for round in 0..CONNECT_ROUNDS {
        swarms.update_all();
        for (peer_index, cursor) in cursors.iter_mut().enumerate() {
            let Some(app) = swarms.apps.get(peer_index) else {
                continue;
            };
            let events: Vec<vocabulary::NetEvent> = cursor
                .read(app.world().resource::<Messages<vocabulary::NetEvent>>())
                .cloned()
                .collect();
            for event in events {
                if let vocabulary::NetEvent::PeerConnected(peer) = event {
                    if peer_index == from && peer == to_peer.id {
                        from_is_connected = true;
                    }
                    if peer_index == to && peer == from_peer.id {
                        to_is_connected = true;
                    }
                }
            }
        }
        if from_is_connected && to_is_connected {
            tracing::debug!(
                stage = "dial",
                round,
                from,
                to,
                from_peer = ?from_peer.id,
                to_peer = ?to_peer.id,
                "both peers connected"
            );
            return Ok(swarms);
        }
        std::thread::sleep(SETTLE);
    }
    Err(format!(
        "dial from {from} to {to} timed out after {CONNECT_ROUNDS} rounds"
    ))
}

// no test_usage necessary

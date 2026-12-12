use std::collections::HashMap;

use bevy::prelude::*;

use crate::peers;
use vocabulary;

pub fn track_peer_connections(
    mut commands: Commands,
    mut events: MessageReader<vocabulary::NetEvent>,
    found_peers: Query<(Entity, &peers::Peer)>,
) {
    let mut peer_entity_by_id: HashMap<vocabulary::PeerId, Entity> = HashMap::new();
    for (entity, peer) in &found_peers {
        peer_entity_by_id.insert((**peer).clone(), entity);
    }
    for event in events.read() {
        match event {
            vocabulary::NetEvent::PeerConnected(id)
            | vocabulary::NetEvent::ConnectionEstablished { peer_id: id, .. } => {
                let entity = peer_entity_by_id
                    .entry(id.clone())
                    .or_insert_with(|| commands.spawn(peers::Peer::from(id.clone())).id());
                let entity = *entity;
                commands.entity(entity).insert(peers::Connected);
            }
            vocabulary::NetEvent::PeerDisconnected(id) => {
                if let Some(entity) = peer_entity_by_id.get(id).copied() {
                    commands.entity(entity).remove::<peers::Connected>();
                }
            }
            _ => {}
        }
    }
}

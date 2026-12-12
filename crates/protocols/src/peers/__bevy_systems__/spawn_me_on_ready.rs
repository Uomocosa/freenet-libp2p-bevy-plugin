use bevy::prelude::*;

use crate::peers;
use vocabulary;

pub fn spawn_me_on_ready(
    mut commands: Commands,
    local_peer: Res<vocabulary::LocalPeer>,
    me_entities: Query<Entity, With<peers::Me>>,
    found_peers: Query<(Entity, &peers::Peer)>,
) {
    let local_peer = local_peer.into_inner();
    let Some(me) = &**local_peer else {
        return;
    };
    if !me_entities.is_empty() {
        return;
    }
    let entity = found_peers
        .iter()
        .find(|(_, peer)| **peer == me.id)
        .map_or_else(
            || commands.spawn(peers::Peer::from(me.id.clone())).id(),
            |(entity, _)| entity,
        );
    commands.entity(entity).insert(peers::Me);
}

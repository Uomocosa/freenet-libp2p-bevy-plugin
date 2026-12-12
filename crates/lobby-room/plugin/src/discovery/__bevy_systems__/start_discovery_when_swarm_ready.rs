use bevy::prelude::*;

use crate::discovery;
use vocabulary;

pub fn start_discovery_when_swarm_ready(
    mut commands: Commands,
    local_peer: Res<vocabulary::LocalPeer>,
    config: Option<Res<discovery::Config>>,
) {
    let local_peer = local_peer.into_inner();
    let Some(peer) = local_peer.as_ref().cloned() else {
        return;
    };
    let Some(config) = config.map(Res::into_inner) else {
        return;
    };
    let state = discovery::state_machine::DiscoveryState::from_ready_peer(peer, config);
    commands.insert_resource(state);
}

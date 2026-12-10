use bevy::prelude::*;

use crate::discovery;
use crate::p2p;

pub fn rebuild_room_roster(
    state: Option<Res<discovery::state_machine::DiscoveryState>>,
    local_peer: Res<p2p::LocalPeer>,
    mut roster: ResMut<discovery::RoomRoster>,
) {
    let is_swarm_ready = local_peer.into_inner().is_some();
    *roster = state
        .map(|state| state.into_inner().room_roster(is_swarm_ready))
        .unwrap_or_default();
}

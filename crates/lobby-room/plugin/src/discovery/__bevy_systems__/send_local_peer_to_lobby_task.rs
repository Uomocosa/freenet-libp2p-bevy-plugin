use bevy::prelude::*;

use crate::discovery;
use vocabulary;

pub fn send_local_peer_to_lobby_task(
    local_peer: Res<vocabulary::LocalPeer>,
    sender: Res<discovery::LocalPeerSender>,
) {
    let local_peer = local_peer.into_inner();
    let Some(peer) = local_peer.as_ref().cloned() else {
        return;
    };
    let Some(ready_tx) = sender
        .into_inner()
        .lock()
        .ok()
        .and_then(|mut guard| guard.take())
    else {
        return;
    };
    let _ = ready_tx.send(peer);
}

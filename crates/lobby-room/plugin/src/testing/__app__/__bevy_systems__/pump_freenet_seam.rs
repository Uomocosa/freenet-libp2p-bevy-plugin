use bevy::prelude::Res;

use crate::p2p;
use crate::testing;
use crate::time;

pub fn pump_freenet_seam(
    seam: Res<testing::FreenetSeam>,
    outbox: Res<testing::FreenetOutbox>,
    local_peer: Option<Res<p2p::LocalPeer>>,
) {
    let seam = seam.into_inner();
    let outbox = outbox.into_inner();
    let local_peer = local_peer.map(Res::into_inner);
    let me = local_peer
        .as_ref()
        .and_then(|peer| peer.as_ref())
        .map_or(&seam.me, |peer| &peer.id);
    let Ok(mut targets_rx) = seam.heartbeat_targets.lock() else {
        return;
    };
    let changed = targets_rx.has_changed().unwrap_or(false);
    let now = std::time::Instant::now();
    let Ok(mut last_publish_at) = seam.last_publish_at.lock() else {
        return;
    };
    let is_due = last_publish_at
        .is_none_or(|last| now.duration_since(last) >= seam.interval_between_heartbeats);
    if !changed && !is_due {
        return;
    }
    let targets = if changed {
        targets_rx.borrow_and_update().clone()
    } else {
        targets_rx.borrow().clone()
    };
    drop(targets_rx);
    let pushed = targets.len();
    for target in targets {
        let lobby = target.build_lobby_delta(me, seam.room_size, time::UnixTime::now());
        tracing::debug!(
            target: "testing",
            room = %target.room.as_str(),
            membership = ?target.membership,
            peer = %me.as_str(),
            rooms = lobby.len(),
            "freenet seam: pushed lobby delta to outbox"
        );
        if let Ok(mut deltas) = outbox.lock() {
            deltas.push(testing::FreenetLobbyDelta {
                key: seam.lobby_key.clone(),
                lobby,
            });
        }
    }
    *last_publish_at = Some(now);
    tracing::debug!(
        target: "testing",
        changed,
        is_due,
        pushed,
        "freenet seam: pump tick"
    );
}

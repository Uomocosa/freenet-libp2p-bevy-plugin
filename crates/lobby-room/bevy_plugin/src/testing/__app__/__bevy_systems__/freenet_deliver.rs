use bevy::prelude::{In, Res};
use bevy::remote::{BrpError, BrpResult};
use serde_json::Value;

use crate::discovery;
use crate::freenet;
use crate::testing;

pub fn freenet_deliver(
    In(params): In<Option<Value>>,
    seam: Option<Res<testing::FreenetSeam>>,
) -> BrpResult {
    let Some(seam) = seam else {
        return Err(BrpError::internal("freenet seam missing"));
    };
    let params = params.unwrap_or(Value::Null);
    let lobby = params.get("lobby").cloned();
    let peers = params.get("peers").cloned();
    let mut delivered_lobby = false;
    let mut delivered_peers = 0usize;
    if let Some(lobby) = lobby {
        let lobby: discovery::Lobby = serde_json::from_value(lobby).map_err(BrpError::internal)?;
        let rooms = lobby.len();
        seam.lobbies
            .send(lobby)
            .map_err(|_| BrpError::internal("freenet seam lobby receiver dropped"))?;
        tracing::debug!(target: "testing", rooms, "freenet seam: delivered lobby");
        delivered_lobby = true;
    }
    if let Some(peers) = peers {
        let peers: Vec<freenet::FreenetPeer> =
            serde_json::from_value(peers).map_err(BrpError::internal)?;
        delivered_peers = peers.len();
        seam.freenet_peers
            .send(peers)
            .map_err(|_| BrpError::internal("freenet seam peers receiver dropped"))?;
        tracing::debug!(
            target: "testing",
            delivered_peers, "freenet seam: delivered peers"
        );
    }
    serde_json::to_value(serde_json::json!({
        "delivered_lobby": delivered_lobby,
        "delivered_peers": delivered_peers,
    }))
    .map_err(BrpError::internal)
}

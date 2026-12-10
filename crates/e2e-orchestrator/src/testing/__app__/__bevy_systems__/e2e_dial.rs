use bevy::prelude::*;
use bevy::remote::{BrpError, BrpResult};
use serde_json::Value;

use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;

pub fn e2e_dial<Payload: p2p::traits::Message>(
    In(params): In<Option<Value>>,
    link: Option<ResMut<p2p::Link<Payload>>>,
) -> BrpResult {
    let addrs: String =
        serde_json::from_value(params.unwrap_or(Value::Null)).map_err(BrpError::internal)?;
    let mut parsed = Vec::new();
    for addr in addrs.split_whitespace() {
        let peer = identity::Peer::try_from(addr)
            .map_err(|error| BrpError::internal(format!("bad dial address {addr}: {error}")))?;
        parsed.push(peer);
    }
    let Some(first) = parsed.first() else {
        return Err(BrpError::internal("dial needs an address"));
    };
    let peer = identity::Peer {
        id: first.id.clone(),
        addrs: parsed.iter().flat_map(|peer| peer.addrs.clone()).collect(),
    };
    let Some(mut link) = link else {
        return Err(BrpError::internal("no p2p link"));
    };
    link.send(p2p::Command::Net(p2p::NetCommand::Dial(peer)));
    Ok(Value::Null)
}

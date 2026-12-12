use bevy::prelude::*;
use bevy::remote::{BrpError, BrpResult};
use serde_json::Value;

use leyline_protocols::p2p;
use vocabulary;

pub fn e2e_dial<Payload: vocabulary::GamePayload>(
    In(params): In<Option<Value>>,
    mailbox: Option<ResMut<vocabulary::EngineMailbox<Payload>>>,
) -> BrpResult {
    let addrs: String =
        serde_json::from_value(params.unwrap_or(Value::Null)).map_err(BrpError::internal)?;
    let mut parsed = Vec::new();
    for addr in addrs.split_whitespace() {
        let peer = vocabulary::Peer::try_from(addr)
            .map_err(|error| BrpError::internal(format!("bad dial address {addr}: {error}")))?;
        parsed.push(peer);
    }
    let Some(first) = parsed.first() else {
        return Err(BrpError::internal("dial needs an address"));
    };
    let peer = vocabulary::Peer {
        id: first.id.clone(),
        addrs: parsed.iter().flat_map(|peer| peer.addrs.clone()).collect(),
    };
    let Some(mut mailbox) = mailbox else {
        return Err(BrpError::internal("no p2p mailbox"));
    };
    mailbox.send(vocabulary::Outgoing::Net(p2p::NetCommand::Dial(peer)));
    Ok(Value::Null)
}

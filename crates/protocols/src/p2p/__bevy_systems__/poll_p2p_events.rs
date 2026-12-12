use bevy::prelude::*;

use crate::p2p;
use vocabulary;

pub fn poll_p2p_events<Payload: vocabulary::GamePayload>(
    mut events: ResMut<p2p::PendingEvents<Payload>>,
    mut commands: ResMut<p2p::PendingCommands<Payload>>,
    mailbox: Option<ResMut<vocabulary::EngineMailbox<Payload>>>,
    mut local_peer: ResMut<vocabulary::LocalPeer>,
    mut observed_addr: ResMut<p2p::ObservedAddr>,
    mut net_event_messages: MessageWriter<vocabulary::NetEvent>,
) {
    let Some(mut mailbox) = mailbox else {
        let dropped = commands.take_all();
        if !dropped.is_empty() {
            tracing::debug!(target: "p2p", dropped = dropped.len(), "p2p commands dropped: no mailbox");
        }
        return;
    };
    for command in commands.take_all() {
        mailbox.send(command);
    }
    let drained = mailbox.drain();
    for event in &drained {
        match event {
            vocabulary::Incoming::Net(vocabulary::NetEvent::Ready(me)) => {
                tracing::info!(target: "p2p", peer = %me.id, addrs = ?me.addrs, "p2p ready");
            }
            vocabulary::Incoming::Error(message) => {
                tracing::warn!(target: "p2p", error = %message, "p2p error");
            }
            _ => {}
        }
    }
    for event in &drained {
        if let vocabulary::Incoming::Net(net_event) = event {
            match net_event {
                vocabulary::NetEvent::Ready(peer) => {
                    **local_peer = Some(peer.clone());
                }
                vocabulary::NetEvent::ObservedAddr(addr) => {
                    **observed_addr = Some(addr.clone());
                }
                _ => {}
            }
            net_event_messages.write(net_event.clone());
        }
    }
    events.extend(drained);
}

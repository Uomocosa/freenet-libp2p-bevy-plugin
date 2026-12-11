use bevy::prelude::*;

use crate::p2p;

pub fn poll_p2p_events<Payload: p2p::traits::Message>(
    mut events: ResMut<p2p::PendingEvents<Payload>>,
    mut commands: ResMut<p2p::PendingCommands<Payload>>,
    link: Option<ResMut<p2p::Link<Payload>>>,
    mut local_peer: ResMut<p2p::LocalPeer>,
    mut observed_addr: ResMut<p2p::ObservedAddr>,
    mut net_event_messages: MessageWriter<p2p::NetEvent>,
) {
    let Some(mut link) = link else {
        let dropped = commands.take_all();
        if !dropped.is_empty() {
            tracing::debug!(target: "p2p", dropped = dropped.len(), "p2p commands dropped: no link");
        }
        return;
    };
    for command in commands.take_all() {
        link.send(command);
    }
    let drained = link.drain();
    for event in &drained {
        match event {
            p2p::Event::Net(p2p::NetEvent::Ready(me)) => {
                tracing::info!(target: "p2p", peer = %me.id, addrs = ?me.addrs, "p2p ready");
            }
            p2p::Event::Error(message) => {
                tracing::warn!(target: "p2p", error = %message, "p2p error");
            }
            _ => {}
        }
    }
    for event in &drained {
        if let p2p::Event::Net(net_event) = event {
            match net_event {
                p2p::NetEvent::Ready(peer) => {
                    **local_peer = Some(peer.clone());
                }
                p2p::NetEvent::ObservedAddr(addr) => {
                    **observed_addr = Some(addr.clone());
                }
                _ => {}
            }
            net_event_messages.write(net_event.clone());
        }
    }
    events.extend(drained);
}

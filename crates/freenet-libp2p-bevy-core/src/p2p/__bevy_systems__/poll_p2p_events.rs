use bevy::prelude::*;

use crate::p2p;

pub fn poll_p2p_events<Payload: p2p::traits::Message>(
    mut events: ResMut<p2p::PendingEvents<Payload>>,
    mut commands: ResMut<p2p::PendingCommands<Payload>>,
    link: Option<ResMut<p2p::Link<Payload>>>,
    mut local_peer: ResMut<p2p::LocalPeer>,
    mut observed_addr: ResMut<p2p::ObservedAddr>,
    mut libp2p_event_messages: MessageWriter<p2p::Libp2pEvent>,
) {
    let Some(mut link) = link else {
        commands.take_all();
        return;
    };
    for command in commands.take_all() {
        link.send(command);
    }
    let drained = link.drain();
    for event in &drained {
        match event {
            p2p::Event::Libp2p(p2p::Libp2pEvent::Ready(me)) => {
                tracing::info!("ready peer_id={} addrs={:?}", me.id, me.addrs);
            }
            p2p::Event::Error(message) => {
                tracing::warn!("p2p error: {message}");
            }
            _ => {}
        }
    }
    for event in &drained {
        if let p2p::Event::Libp2p(libp2p_event) = event {
            match libp2p_event {
                p2p::Libp2pEvent::Ready(peer) => {
                    **local_peer = Some(peer.clone());
                }
                p2p::Libp2pEvent::ObservedAddr(addr) => {
                    **observed_addr = Some(addr.clone());
                }
                _ => {}
            }
            libp2p_event_messages.write(libp2p_event.clone());
        }
    }
    events.extend(drained);
}

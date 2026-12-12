use bevy::prelude::*;

use crate::direct_dial;
use vocabulary;

pub fn translate_net_events_to_dial_inputs(
    mut events: MessageReader<vocabulary::NetEvent>,
    mut inputs: MessageWriter<direct_dial::state_machine::Input>,
) {
    for event in events.read() {
        match event {
            vocabulary::NetEvent::PeerConnected(id) => {
                inputs.write(direct_dial::state_machine::Input::PeerConnected(id.clone()));
            }
            vocabulary::NetEvent::PeerDisconnected(id) => {
                inputs.write(direct_dial::state_machine::Input::PeerDisconnected(
                    id.clone(),
                ));
            }
            vocabulary::NetEvent::DialFailed { peer_id, .. } => {
                inputs.write(direct_dial::state_machine::Input::DialFailed(
                    peer_id.clone(),
                ));
            }
            vocabulary::NetEvent::PeerListenAddrs { peer_id, addrs } => {
                inputs.write(direct_dial::state_machine::Input::PeerListenAddrs(
                    vocabulary::Peer {
                        id: peer_id.clone(),
                        addrs: addrs.clone(),
                    },
                ));
            }
            _ => {}
        }
    }
}

use bevy::prelude::*;

use crate::discovery;
use crate::p2p;

pub fn translate_libp2p_events_to_discovery_inputs(
    mut events: MessageReader<p2p::Libp2pEvent>,
    mut inputs: MessageWriter<discovery::state_machine::Input>,
) {
    for event in events.read() {
        inputs.write(discovery::state_machine::Input::Libp2pEvent(event.clone()));
    }
}

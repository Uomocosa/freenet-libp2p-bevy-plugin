use bevy::prelude::*;

use crate::discovery;

pub fn translate_net_events_to_discovery_inputs(
    mut events: MessageReader<vocabulary::NetEvent>,
    mut inputs: MessageWriter<discovery::state_machine::Input>,
) {
    for event in events.read() {
        inputs.write(discovery::state_machine::Input::NetEvent(event.clone()));
    }
}

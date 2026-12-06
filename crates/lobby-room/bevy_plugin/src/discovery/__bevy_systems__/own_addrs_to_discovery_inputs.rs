use bevy::prelude::*;

use crate::discovery;
use crate::identity;
use crate::p2p;

pub fn own_addrs_to_discovery_inputs(
    observed_addr: Res<p2p::ObservedAddr>,
    mut inputs: MessageWriter<discovery::state_machine::Input>,
) {
    if !observed_addr.is_changed() {
        return;
    }
    let observed_addr = observed_addr.into_inner();
    let Some(addr) = observed_addr.as_ref().cloned() else {
        return;
    };
    inputs.write(discovery::state_machine::Input::OwnAddrsChanged(
        identity::PeerAddr::dialable(vec![addr]),
    ));
}

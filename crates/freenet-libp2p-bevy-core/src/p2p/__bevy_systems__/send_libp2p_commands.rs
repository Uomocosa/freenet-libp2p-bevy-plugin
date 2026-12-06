use bevy::prelude::*;

use crate::p2p;

pub fn send_libp2p_commands<Payload: p2p::traits::Message>(
    mut commands: MessageReader<p2p::Libp2pCommand>,
    link: Option<ResMut<p2p::Link<Payload>>>,
) {
    let Some(mut link) = link else {
        commands.clear();
        return;
    };
    for command in commands.read() {
        link.send(p2p::Command::Net(command.clone()));
    }
}

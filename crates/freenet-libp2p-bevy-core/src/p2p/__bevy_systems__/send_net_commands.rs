use bevy::prelude::*;

use crate::p2p;

pub fn send_net_commands<Payload: p2p::traits::Message>(
    mut commands: MessageReader<p2p::NetCommand>,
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

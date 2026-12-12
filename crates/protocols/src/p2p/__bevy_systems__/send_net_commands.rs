use bevy::prelude::*;

use crate::p2p;
use vocabulary;

pub fn send_net_commands<Payload: vocabulary::GamePayload>(
    mut commands: MessageReader<p2p::NetCommand>,
    mailbox: Option<ResMut<vocabulary::EngineMailbox<Payload>>>,
) {
    let Some(mut mailbox) = mailbox else {
        commands.clear();
        return;
    };
    for command in commands.read() {
        mailbox.send(vocabulary::Outgoing::Net(command.clone()));
    }
}

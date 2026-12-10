use bevy::prelude::*;

use crate::discovery;
use crate::p2p;
use vocabulary;

pub fn follow_room(
    mut events: MessageReader<discovery::Event>,
    mut commands: MessageWriter<p2p::NetCommand>,
) {
    for event in events.read() {
        match event {
            discovery::Event::Joined(room) => {
                commands.write(p2p::NetCommand::SubscribeZone {
                    zone: vocabulary::ZoneName::clone(room),
                });
            }
            discovery::Event::Left(room) => {
                commands.write(p2p::NetCommand::UnsubscribeZone {
                    zone: vocabulary::ZoneName::clone(room),
                });
            }
            _ => {}
        }
    }
}

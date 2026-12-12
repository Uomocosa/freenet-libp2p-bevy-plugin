use bevy::prelude::*;

use crate::discovery;
use vocabulary;

pub fn follow_room(
    mut events: MessageReader<discovery::Event>,
    mut commands: MessageWriter<vocabulary::NetCommand>,
) {
    for event in events.read() {
        match event {
            discovery::Event::Joined(room) => {
                commands.write(vocabulary::NetCommand::SubscribeZone {
                    zone: vocabulary::ZoneName::clone(room),
                });
            }
            discovery::Event::Left(room) => {
                commands.write(vocabulary::NetCommand::UnsubscribeZone {
                    zone: vocabulary::ZoneName::clone(room),
                });
            }
            _ => {}
        }
    }
}

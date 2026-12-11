use bevy::prelude::*;
use lobby_room_plugin::vocabulary;

#[derive(Resource, Deref)]
pub struct LocalUser(pub vocabulary::Username);

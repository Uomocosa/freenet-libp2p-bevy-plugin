use bevy::prelude::*;
use freenet_libp2p_bevy_plugin::vocabulary;

#[derive(Resource, Deref)]
pub struct LocalUser(pub vocabulary::Username);

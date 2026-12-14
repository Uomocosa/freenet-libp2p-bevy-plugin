use bevy::prelude::Resource;
use derive_more::Deref;

use vocabulary;

#[derive(Resource, Deref)]
pub struct WatchedGame(pub vocabulary::GameId);

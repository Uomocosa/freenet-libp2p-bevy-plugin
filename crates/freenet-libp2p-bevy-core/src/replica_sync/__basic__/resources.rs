use bevy::prelude::{Resource, Timer};
use derive_more::{Deref, DerefMut};

use vocabulary;

#[derive(Resource, Deref)]
pub struct SyncGame(pub vocabulary::GameId);

#[derive(Resource, Deref, DerefMut)]
pub struct AntiEntropyTimer(pub Timer);

#[derive(Resource, Deref, DerefMut)]
pub struct HistoryWriteTimer(pub Timer);

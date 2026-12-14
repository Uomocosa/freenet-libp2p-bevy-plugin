use bevy::prelude::{Resource, Timer};
use derive_more::{Deref, DerefMut};

#[derive(Resource, Deref, DerefMut)]
pub struct HistoryWriteTimer(pub Timer);

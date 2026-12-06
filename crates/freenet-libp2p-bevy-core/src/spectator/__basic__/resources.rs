use bevy::prelude::Resource;
use derive_more::{Deref, DerefMut};

use crate::identity;
use crate::spectator;

#[derive(Resource, Deref)]
pub struct SpectatorGame(pub identity::GameId);

#[derive(Resource, Deref, DerefMut)]
pub struct SpectatorInputs<Op, Snap>(pub Vec<spectator::MachineInput<Op, Snap>>);

#[derive(Resource, Default, Deref, DerefMut)]
pub struct SpectatorCount(pub usize);

use bevy::prelude::Resource;
use derive_more::{Deref, DerefMut};

use crate::spectator;

#[derive(Resource, Deref, DerefMut)]
pub struct MachineInbox<Op, Snap>(pub Vec<spectator::MachineInput<Op, Snap>>);

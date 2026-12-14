use bevy::prelude::Resource;
use derive_more::{Deref, DerefMut};

use crate::direct_dial;

#[derive(Resource, Debug, Default, Clone, PartialEq, Eq, Deref, DerefMut)]
pub struct OwnShareAddress(pub Option<direct_dial::OwnAddress>);

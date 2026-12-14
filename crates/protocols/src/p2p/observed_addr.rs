use bevy::prelude::Resource;
use derive_more::{Deref, DerefMut};

use vocabulary;

#[derive(Resource, Deref, DerefMut, Default)]
pub struct ObservedAddr(pub Option<vocabulary::PeerAddr>);

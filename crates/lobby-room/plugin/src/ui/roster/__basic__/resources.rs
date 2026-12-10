use std::collections::HashMap;

use bevy::prelude::{Handle, Image, Resource};
use derive_more::{Deref, DerefMut};
use vocabulary;

#[derive(Resource, Debug, Default, Deref, DerefMut)]
pub struct MemberIcons(pub HashMap<vocabulary::PeerId, Handle<Image>>);

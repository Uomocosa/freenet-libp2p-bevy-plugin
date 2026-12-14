use std::collections::BTreeMap;

use bevy::prelude::Resource;
use derive_more::{Deref, DerefMut};

use crate::presence;
use vocabulary;

#[derive(Resource, Debug, Default, Clone, PartialEq, Eq, Deref, DerefMut)]
pub struct PeerPresence(pub BTreeMap<vocabulary::PeerId, presence::Whereabouts>);

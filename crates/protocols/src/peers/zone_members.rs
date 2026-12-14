use bevy::prelude::{Component, Entity};
use derive_more::Deref;

use crate::peers;

#[derive(Component, Debug, Default, Clone, PartialEq, Eq, Deref)]
#[relationship_target(relationship = peers::InZone)]
pub struct ZoneMembers(Vec<Entity>);

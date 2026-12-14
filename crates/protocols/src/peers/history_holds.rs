use bevy::prelude::{Component, Entity};
use derive_more::Deref;

use crate::peers;

#[derive(Component, Debug, Default, Clone, PartialEq, Eq, Deref)]
#[relationship_target(relationship = peers::HeldBy, linked_spawn)]
pub struct HistoryHolds(Vec<Entity>);

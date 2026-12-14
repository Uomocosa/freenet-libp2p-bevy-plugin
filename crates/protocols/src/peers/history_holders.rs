use bevy::prelude::{Component, Entity};
use derive_more::Deref;

use crate::peers;

#[derive(Component, Debug, Default, Clone, PartialEq, Eq, Deref)]
#[relationship_target(relationship = peers::HoldOf, linked_spawn)]
pub struct HistoryHolders(Vec<Entity>);

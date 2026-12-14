use bevy::prelude::{Component, Entity};
use derive_more::Deref;

use crate::peers;

#[derive(Component, Debug, Clone, PartialEq, Eq, Deref)]
#[relationship(relationship_target = peers::HistoryHolders)]
pub struct HoldOf(pub Entity);

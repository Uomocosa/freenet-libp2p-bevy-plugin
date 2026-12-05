use atomic_delegate_macros::atomic_delegates;
use derive_more::{Deref, Display, From};
use serde::{Deserialize, Serialize};

use crate::GameId;
use crate::ZoneName;

/// A pub/sub topic derived from a game and a zone.
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, Deref, Display, From,
)]
#[cfg_attr(feature = "bevy", derive(bevy_reflect::Reflect))]
#[cfg_attr(feature = "bevy", reflect(Hash))]
#[from(forward)]
pub struct Topic(pub String);

#[atomic_delegates]
impl Topic {
    pub fn from_zone(game: &GameId, zone: &ZoneName) -> Topic {}
    pub fn from_replica_sync(game: &GameId, zone: &ZoneName) -> Topic {}
}

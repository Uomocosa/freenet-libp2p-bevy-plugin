use bevy::prelude::Component;

use crate::spectator;
use vocabulary;

#[derive(Component)]
pub struct Spectated<S> {
    pub slot: spectator::SpectateSlot,
    pub zone: vocabulary::ZoneName,
    pub state: S,
    pub freshness: spectator::SpectateFreshness,
}

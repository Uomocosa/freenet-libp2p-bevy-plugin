use bevy::prelude::App;

use crate::testing;
use vocabulary;

pub fn app_mut<Payload: vocabulary::GamePayload>(
    swarms: &mut testing::Swarms<Payload>,
    index: usize,
) -> Result<&mut App, String> {
    swarms
        .apps
        .get_mut(index)
        .map(|app| &mut **app)
        .ok_or_else(|| format!("peer index {index} is out of range"))
}

// no test_usage necessary

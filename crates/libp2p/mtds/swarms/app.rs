use bevy::prelude::App;

use crate::testing;
use vocabulary;

pub fn app<Payload: vocabulary::GamePayload>(
    swarms: &testing::Swarms<Payload>,
    index: usize,
) -> Result<&App, String> {
    swarms
        .apps
        .get(index)
        .map(|app| &**app)
        .ok_or_else(|| format!("peer index {index} is out of range"))
}

// no test_usage necessary

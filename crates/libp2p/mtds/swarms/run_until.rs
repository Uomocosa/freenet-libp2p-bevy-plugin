use std::time::Duration;

use bevy::ecs::message::MessageCursor;
use bevy::prelude::Messages;

use crate::testing;
use vocabulary;

const SETTLE: Duration = Duration::from_millis(5);

pub fn run_until<Payload: vocabulary::GamePayload>(
    swarms: &mut testing::Swarms<Payload>,
    stage: &str,
    rounds: usize,
    mut done: impl FnMut(&mut testing::Swarms<Payload>) -> bool,
) -> Result<(), String> {
    let mut history_cursors: Vec<MessageCursor<vocabulary::NetEvent>> = swarms
        .apps
        .iter()
        .map(|app| {
            app.world()
                .resource::<Messages<vocabulary::NetEvent>>()
                .get_cursor()
        })
        .collect();
    for round in 0..rounds {
        swarms.update_all();
        for (player_index, cursor) in history_cursors.iter_mut().enumerate() {
            let Some(app) = swarms.apps.get(player_index) else {
                continue;
            };
            let messages = app.world().resource::<Messages<vocabulary::NetEvent>>();
            for event in cursor.read(messages) {
                tracing::trace!(stage, player_index, round, ?event, "net event");
            }
        }
        if done(swarms) {
            tracing::debug!(stage, round, "condition met");
            return Ok(());
        }
        std::thread::sleep(SETTLE);
    }
    Err(format!("{stage} timed out after {rounds} rounds"))
}

// no test_usage necessary

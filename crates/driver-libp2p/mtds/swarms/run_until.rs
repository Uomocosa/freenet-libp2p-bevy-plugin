use std::time::Duration;

use bevy::ecs::message::MessageCursor;
use bevy::prelude::Messages;

use crate::testing;
use freenet_libp2p_bevy_core::p2p;

const SETTLE: Duration = Duration::from_millis(5);

pub fn run_until<Payload: p2p::traits::Message>(
    swarms: &mut testing::Swarms<Payload>,
    stage: &str,
    rounds: usize,
    mut done: impl FnMut(&mut testing::Swarms<Payload>) -> bool,
) -> Result<(), String> {
    let mut history_cursors: Vec<MessageCursor<p2p::NetEvent>> = swarms
        .apps
        .iter()
        .map(|app| {
            app.world()
                .resource::<Messages<p2p::NetEvent>>()
                .get_cursor()
        })
        .collect();
    for round in 0..rounds {
        swarms.update_all();
        for (player_index, cursor) in history_cursors.iter_mut().enumerate() {
            let Some(app) = swarms.apps.get(player_index) else {
                continue;
            };
            let messages = app.world().resource::<Messages<p2p::NetEvent>>();
            for event in cursor.read(messages) {
                if let p2p::NetEvent::HistoryRecordStored { id } = event {
                    tracing::debug!(stage, player_index, round, ?id, "HistoryRecordStored seen");
                }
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

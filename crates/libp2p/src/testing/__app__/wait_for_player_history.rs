use bevy::ecs::message::MessageCursor;
use bevy::prelude::Messages;

use crate::testing;
use vocabulary;

pub fn wait_for_player_history<Payload: vocabulary::GamePayload>(
    swarms: &mut testing::Swarms<Payload>,
    players: &[(usize, &vocabulary::HistoryKeyPrefix)],
    rounds: usize,
) -> Result<(), String> {
    let mut cursors = Vec::with_capacity(players.len());
    for &(player_index, prefix) in players {
        tracing::debug!(
            stage = "wait_for_player_history",
            player_index,
            ?prefix,
            rounds,
            "waiting for this player's history manifest"
        );
        let cursor: MessageCursor<vocabulary::NetEvent> = swarms
            .app(player_index)?
            .world()
            .resource::<Messages<vocabulary::NetEvent>>()
            .get_cursor();
        cursors.push((player_index, prefix, cursor));
    }
    let mut seen: Vec<bool> = vec![false; players.len()];
    let result = swarms.run_until("all players' history", rounds, |swarms| {
        for (index, (player_index, prefix, cursor)) in cursors.iter_mut().enumerate() {
            let Some(player) = swarms.app(*player_index).ok() else {
                continue;
            };
            let messages = player.world().resource::<Messages<vocabulary::NetEvent>>();
            for event in cursor.read(messages) {
                if let vocabulary::NetEvent::HistoryRecordStored { id } = event {
                    tracing::debug!(
                        stage = "wait_for_player_history",
                        player_index,
                        ?id,
                        "HistoryRecordStored seen"
                    );
                }
                if let vocabulary::NetEvent::HistoryRecordStored {
                    id: vocabulary::ZoneHistoryRecordKind::Manifest(stored),
                } = event
                    && stored == *prefix
                    && let Some(history_seen) = seen.get_mut(index)
                {
                    *history_seen = true;
                }
            }
        }
        seen.iter().all(|history_seen| *history_seen)
    });
    match result {
        Ok(()) => Ok(()),
        Err(timeout) => {
            let missing: Vec<String> = players
                .iter()
                .zip(&seen)
                .filter(|(_, history_seen)| !**history_seen)
                .map(|((player_index, prefix), _)| format!("{player_index}:{prefix:?}"))
                .collect();
            Err(format!(
                "{timeout}; missing history for players [{}]",
                missing.join(", ")
            ))
        }
    }
}

// no test_usage necessary

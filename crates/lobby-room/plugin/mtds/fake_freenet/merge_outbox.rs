use freenet_stdlib::prelude::{ContractInterface, Parameters, State, StateDelta, UpdateData};
use lobby_room_contract::LobbyContract;
use tracing::{debug, warn};

use crate::discovery;
use crate::testing;

pub async fn merge_outbox(
    fake: &testing::harness::FakeFreenet,
    response: testing::FreenetOutboxResponse,
) {
    let empty_lobby = || bincode::serialize(&discovery::Lobby::default()).unwrap_or_default();
    let mut state = fake.state.lock().await;
    state
        .merged_states
        .entry(response.key.clone())
        .or_insert_with(empty_lobby);
    for delta in response.deltas {
        let key = delta.key;
        let current = state
            .merged_states
            .get(&key)
            .cloned()
            .unwrap_or_else(empty_lobby);
        let delta_bytes = bincode::serialize(&delta.lobby).unwrap_or_default();
        let update = UpdateData::Delta(StateDelta::from(delta_bytes));
        let merged = match LobbyContract::update_state(
            Parameters::from(key.as_bytes().to_vec()),
            State::from(current),
            vec![update],
        ) {
            Ok(merged) => merged,
            Err(error) => {
                warn!(target: "testing", key = %key, %error, "fake-freenet: merge failed, skipped delta");
                continue;
            }
        };
        let next_state = merged.new_state.map_or_else(
            || state.merged_states.get(&key).cloned().unwrap_or_default(),
            |new_state| new_state.as_ref().to_vec(),
        );
        state.merged_states.insert(key, next_state);
    }
    debug!(target: "testing", key = %response.key, keys = state.merged_states.len(), "fake-freenet: merged outbox");
    drop(state);
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::discovery;
    use crate::testing;

    #[tokio::test]
    async fn test_usage() {
        let fake = testing::harness::FakeFreenet::new();
        let response: testing::FreenetOutboxResponse = serde_json::from_value(json!(
            testing::freenet_outbox_response("token-a", "room-a", "peer-a")
        ))
        .expect("decode outbox");
        fake.merge_outbox(response).await;
        let bytes = {
            let state = fake.state.lock().await;
            state
                .merged_states
                .get("token-a")
                .cloned()
                .expect("token-a state")
        };
        let lobby: discovery::Lobby = bincode::deserialize(&bytes).expect("decode lobby");
        assert!(lobby.contains_key(&discovery::RoomName::from("room-a")));
    }
}

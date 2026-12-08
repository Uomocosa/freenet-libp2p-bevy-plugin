use freenet_stdlib::prelude::{ContractInterface, Parameters, State, StateDelta, UpdateData};
use lobby_contract::LobbyContract;

use crate::discovery;
use crate::testing;

pub async fn merge_delta(
    fake: &testing::harness::FakeFreenet,
    delta: discovery::Lobby,
) -> Result<discovery::Lobby, String> {
    let mut state = fake.state.lock().await;
    let delta_bytes = bincode::serialize(&delta)
        .map_err(|error| format!("fake-freenet serialize delta: {error}"))?;
    let update = UpdateData::Delta(StateDelta::from(delta_bytes));
    let merged = LobbyContract::update_state(
        Parameters::from(Vec::new()),
        State::from(state.merged_state.clone()),
        vec![update],
    )
    .map_err(|error| format!("fake-freenet merge: {error}"))?;
    let merged_state = merged.new_state.map_or_else(
        || state.merged_state.clone(),
        |new_state| new_state.as_ref().to_vec(),
    );
    let merged_lobby: discovery::Lobby = bincode::deserialize(&merged_state).unwrap_or_default();
    state.merged_state = merged_state;
    drop(state);
    Ok(merged_lobby)
}

// no test_usage necessary

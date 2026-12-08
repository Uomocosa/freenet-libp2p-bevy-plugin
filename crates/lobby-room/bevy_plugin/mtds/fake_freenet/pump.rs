use freenet_stdlib::prelude::{ContractInterface, Parameters, State, StateDelta, UpdateData};
use lobby_contract::LobbyContract;
use tracing::debug;

use crate::discovery;
use crate::testing;

pub async fn pump(fake: &testing::harness::FakeFreenet) -> Result<(), String> {
    let (peers, paused, merged_state) = {
        let state = fake.state.lock().await;
        (
            state.peers.clone(),
            state.paused,
            state.merged_state.clone(),
        )
    };
    if paused {
        debug!(target: "testing", peers = peers.len(), "fake-freenet: pump skipped (paused)");
        return Ok(());
    }
    let mut current_state = merged_state;
    for (name, port) in &peers {
        let client = freenet_libp2p_bevy_core::testing::harness::BrpClient::new(*port);
        let deltas: Vec<discovery::Lobby> = client
            .call("freenet/outbox", serde_json::Value::Null)
            .await
            .map_err(|error| format!("fake-freenet outbox {name}: {error}"))?;
        if !deltas.is_empty() {
            debug!(target: "testing", peer = %name, deltas = deltas.len(), "fake-freenet: drained outbox");
        }
        for delta in deltas {
            let delta_bytes = bincode::serialize(&delta)
                .map_err(|error| format!("fake-freenet serialize delta: {error}"))?;
            let update = UpdateData::Delta(StateDelta::from(delta_bytes));
            let merged = LobbyContract::update_state(
                Parameters::from(Vec::new()),
                State::from(current_state.clone()),
                vec![update],
            )
            .map_err(|error| format!("fake-freenet merge: {error}"))?;
            current_state = merged
                .new_state
                .map_or(current_state, |new_state| new_state.as_ref().to_vec());
        }
    }
    let merged_lobby: discovery::Lobby = bincode::deserialize(&current_state).unwrap_or_default();
    let rooms = merged_lobby.len();
    debug!(target: "testing", peers = peers.len(), rooms, "fake-freenet: delivering merged lobby");
    for (name, port) in &peers {
        let client = freenet_libp2p_bevy_core::testing::harness::BrpClient::new(*port);
        let _: serde_json::Value = client
            .call(
                "freenet/deliver",
                serde_json::json!({ "lobby": merged_lobby.clone() }),
            )
            .await
            .map_err(|error| format!("fake-freenet deliver {name}: {error}"))?;
        debug!(target: "testing", peer = %name, rooms, "fake-freenet: delivered");
    }
    let mut state = fake.state.lock().await;
    state.merged_state = current_state;
    drop(state);
    Ok(())
}

// no test_usage necessary

use tracing::debug;

use crate::discovery;
use crate::testing;

pub async fn drop_room(fake: &testing::harness::FakeFreenet, room: &discovery::RoomName) {
    let mut state = fake.state.lock().await;
    for merged_state in state.merged_states.values_mut() {
        let mut lobby: discovery::Lobby = bincode::deserialize(merged_state).unwrap_or_default();
        lobby.remove(room);
        *merged_state = bincode::serialize(&lobby).unwrap_or_default();
    }
    drop(state);
    debug!(target: "testing", room = %room.as_str(), "fake-freenet: dropped room");
}

// no test_usage necessary

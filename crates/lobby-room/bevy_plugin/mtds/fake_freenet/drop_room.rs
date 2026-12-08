use tracing::debug;

use crate::discovery;
use crate::testing;

pub async fn drop_room(fake: &testing::harness::FakeFreenet, room: &discovery::RoomName) {
    let mut state = fake.state.lock().await;
    let mut lobby: discovery::Lobby = bincode::deserialize(&state.merged_state).unwrap_or_default();
    lobby.remove(room);
    state.merged_state = bincode::serialize(&lobby).unwrap_or_default();
    drop(state);
    debug!(target: "testing", room = %room.as_str(), "fake-freenet: dropped room");
}

// no test_usage necessary

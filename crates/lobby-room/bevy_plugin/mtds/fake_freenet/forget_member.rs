use tracing::debug;

use crate::discovery;
use crate::identity;
use crate::testing;

pub async fn forget_member(
    fake: &testing::harness::FakeFreenet,
    room: &discovery::RoomName,
    peer: &identity::PeerId,
) {
    let mut state = fake.state.lock().await;
    for merged_state in state.merged_states.values_mut() {
        let mut lobby: discovery::Lobby = bincode::deserialize(merged_state).unwrap_or_default();
        if let Some(entry) = lobby.get_mut(room) {
            entry.members.remove(peer);
        }
        *merged_state = bincode::serialize(&lobby).unwrap_or_default();
    }
    drop(state);
    debug!(target: "testing", room = %room.as_str(), peer = %peer.as_str(), "fake-freenet: forgot member");
}

// no test_usage necessary

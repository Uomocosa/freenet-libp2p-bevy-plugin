use std::sync::Arc;
use std::time::Duration;

use atomic_delegate_macros::atomic_delegates;
use tokio::sync::Mutex;
use tokio::task::JoinHandle;

use crate::discovery;
use crate::testing;
use vocabulary;

#[derive(Clone, Debug)]
pub struct FakeFreenet {
    pub(crate) state: Arc<Mutex<testing::harness::FakeFreenetState>>,
    pub(crate) pump_interval: Duration,
}

impl Default for FakeFreenet {
    fn default() -> Self {
        Self::new()
    }
}

impl FakeFreenet {
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(
                testing::harness::FakeFreenetState::from_empty_lobby(),
            )),
            pump_interval: Duration::from_millis(100),
        }
    }
}

#[atomic_delegates]
impl FakeFreenet {
    pub async fn register_peer(&self, name: impl Into<String>, port: u16) {}
    pub async fn pause(&self) {}
    pub async fn resume(&self) {}
    pub async fn drop_room(&self, room: &discovery::RoomName) {}
    pub async fn forget_member(&self, room: &discovery::RoomName, peer: &vocabulary::PeerId) {}
    pub async fn pump(&self) -> Result<(), String> {}
    pub async fn merge_delta(
        &self,
        key: &str,
        delta: discovery::Lobby,
    ) -> Result<discovery::Lobby, String> {
    }
    pub async fn merge_outbox(&self, response: testing::FreenetOutboxResponse) {}
    #[must_use]
    pub fn spawn_pump_task(&self) -> JoinHandle<()> {}
}

#[cfg(test)]
mod tests {
    use super::FakeFreenet;
    use crate::discovery;
    use crate::time;
    use std::collections::BTreeMap;
    use vocabulary;

    #[tokio::test]
    async fn test_usage() {
        let room_with_member = |room: &str, peer: &str| -> discovery::Lobby {
            discovery::Lobby::from([(
                discovery::RoomName::from(room),
                discovery::Room {
                    room_size: discovery::RoomSize::DEFAULT,
                    created_at: time::UnixTime::from_secs(10),
                    members: BTreeMap::from([(
                        vocabulary::PeerId::from(peer),
                        discovery::RoomMember {
                            peer: vocabulary::Peer {
                                id: vocabulary::PeerId::from(peer),
                                addrs: Vec::new(),
                            },
                            updated_at: time::UnixTime::from_secs(20),
                            display_name: Some(vocabulary::Username(peer.to_owned())),
                            membership: discovery::RoomMembership::Occupant,
                        },
                    )]),
                },
            )])
        };
        let fake = FakeFreenet::new();
        let delta_a = room_with_member("room-a", "peer-a");
        let delta_b = room_with_member("room-a", "peer-b");
        let _ = fake.merge_delta("token-a", delta_a).await.expect("merge a");
        let merged = fake.merge_delta("token-a", delta_b).await.expect("merge b");
        let room = merged
            .get(&discovery::RoomName::from("room-a"))
            .expect("room present");
        assert!(
            room.members
                .contains_key(&vocabulary::PeerId::from("peer-a"))
        );
        assert!(
            room.members
                .contains_key(&vocabulary::PeerId::from("peer-b"))
        );
    }
}

use std::collections::HashMap;
use std::time::Duration;

use freenet_stdlib::prelude::{ContractInterface, Parameters, State, StateDelta, UpdateData};
use lobby_contract::LobbyContract;
use serde_json::Value;
use tracing::{debug, warn};

use crate::discovery;
use crate::testing;

const PEER_CALL_TIMEOUT: Duration = Duration::from_secs(5);

const MAX_CONSECUTIVE_PEER_FAILURES: usize = 3;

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
    let mut failures: HashMap<String, usize> = HashMap::new();
    let mut live_peers = Vec::new();
    for (name, port) in &peers {
        let client = freenet_libp2p_bevy_core::testing::harness::BrpClient::new(*port);
        let outbox = tokio::time::timeout(
            PEER_CALL_TIMEOUT,
            client.call::<Vec<discovery::Lobby>>("freenet/outbox", Value::Null),
        )
        .await;
        let deltas = match outbox {
            Ok(Ok(deltas)) => deltas,
            Ok(Err(error)) => {
                warn!(target: "testing", peer = %name, %error, "fake-freenet: outbox failed, skipping peer");
                let count = failures.entry(name.clone()).or_default();
                *count = count.saturating_add(1);
                continue;
            }
            Err(_) => {
                warn!(target: "testing", peer = %name, "fake-freenet: outbox timed out, skipping peer");
                let count = failures.entry(name.clone()).or_default();
                *count = count.saturating_add(1);
                continue;
            }
        };
        failures.remove(name);
        live_peers.push((name, port));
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
    debug!(target: "testing", peers = live_peers.len(), rooms, "fake-freenet: delivering merged lobby");
    for (name, port) in live_peers {
        let client = freenet_libp2p_bevy_core::testing::harness::BrpClient::new(*port);
        let delivered = tokio::time::timeout(
            PEER_CALL_TIMEOUT,
            client.call::<Value>(
                "freenet/deliver",
                serde_json::json!({ "lobby": merged_lobby.clone() }),
            ),
        )
        .await;
        match delivered {
            Ok(Ok(_)) => debug!(target: "testing", peer = %name, rooms, "fake-freenet: delivered"),
            Ok(Err(error)) => {
                warn!(target: "testing", peer = %name, %error, "fake-freenet: deliver failed, skipping peer");
                let count = failures.entry(name.clone()).or_default();
                *count = count.saturating_add(1);
            }
            Err(_) => {
                warn!(target: "testing", peer = %name, "fake-freenet: deliver timed out, skipping peer");
                let count = failures.entry(name.clone()).or_default();
                *count = count.saturating_add(1);
            }
        }
    }
    let mut state = fake.state.lock().await;
    state.merged_state = current_state;
    state.peers.retain(|(name, _)| {
        failures
            .get(name)
            .is_none_or(|count| *count < MAX_CONSECUTIVE_PEER_FAILURES)
    });
    for (name, count) in &failures {
        if *count >= MAX_CONSECUTIVE_PEER_FAILURES {
            warn!(target: "testing", peer = %name, count = *count, "fake-freenet: unregistered peer after repeated failures");
        }
    }
    drop(state);
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::net::{Ipv4Addr, TcpListener};

    use serde_json::json;

    use super::pump;
    use crate::discovery;
    use crate::identity;
    use crate::testing;
    use crate::time;

    #[tokio::test]
    async fn test_usage() {
        let lobby_with = |room: &str, peer: &str| -> discovery::Lobby {
            discovery::Lobby::from([(
                discovery::RoomName::from(room),
                discovery::Room {
                    room_size: discovery::RoomSize::DEFAULT,
                    created_at: time::UnixTime::from_secs(10),
                    members: BTreeMap::from([(
                        identity::PeerId::from(peer),
                        discovery::RoomMember {
                            peer: identity::Peer {
                                id: identity::PeerId::from(peer),
                                addrs: Vec::new(),
                            },
                            updated_at: time::UnixTime::from_secs(20),
                            display_name: Some(identity::Username(peer.to_owned())),
                            membership: discovery::RoomMembership::Occupant,
                        },
                    )]),
                },
            )])
        };
        let outbox = json!([lobby_with("room-a", "peer-a")]);
        let live = testing::BrpPeerServer::start(outbox)
            .await
            .expect("start peer");
        let dead_port = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .expect("bind free port")
            .local_addr()
            .expect("local addr")
            .port();
        let fake = testing::harness::FakeFreenet::new();
        fake.register_peer("dead-peer", dead_port).await;
        fake.register_peer("live-peer", live.port).await;
        let pumped = pump(&fake).await;
        assert!(pumped.is_ok(), "pump survives a dead peer: {pumped:?}");

        let lobby = {
            let delivered = live.delivered.lock().await;
            delivered.first().cloned().expect("live peer got a lobby")
        };
        assert!(lobby.contains_key(&discovery::RoomName::from("room-a")));
    }
}

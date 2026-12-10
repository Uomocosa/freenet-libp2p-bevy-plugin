use std::collections::HashMap;
use std::time::Duration;

use serde_json::Value;
use tracing::{debug, warn};

use crate::discovery;
use crate::testing;

const PEER_CALL_TIMEOUT: Duration = Duration::from_secs(5);

const MAX_CONSECUTIVE_PEER_FAILURES: usize = 3;

pub async fn pump(fake: &testing::harness::FakeFreenet) -> Result<(), String> {
    let (peers, paused, peer_keys) = {
        let state = fake.state.lock().await;
        (state.peers.clone(), state.paused, state.peer_keys.clone())
    };
    if paused {
        debug!(target: "testing", peers = peers.len(), "fake-freenet: pump skipped (paused)");
        return Ok(());
    }
    let mut peer_keys = peer_keys;
    let mut failures: HashMap<String, usize> = HashMap::new();
    let mut live_peers = Vec::new();
    for (name, port) in &peers {
        let client = leyline_e2e_orchestrator::testing::harness::BrpClient::new(*port);
        let outbox = tokio::time::timeout(
            PEER_CALL_TIMEOUT,
            client.call::<testing::FreenetOutboxResponse>("freenet/outbox", Value::Null),
        )
        .await;
        let response = match outbox {
            Ok(Ok(response)) => response,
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
        peer_keys.insert(name.clone(), response.key.clone());
        if !response.deltas.is_empty() {
            debug!(target: "testing", peer = %name, key = %response.key, deltas = response.deltas.len(), "fake-freenet: drained outbox");
        }
        fake.merge_outbox(response).await;
    }
    let merged_states = {
        let state = fake.state.lock().await;
        state.merged_states.clone()
    };
    debug!(target: "testing", peers = live_peers.len(), keys = merged_states.len(), "fake-freenet: delivering lobbies");
    for (name, port) in live_peers {
        let Some(key) = peer_keys.get(name) else {
            warn!(target: "testing", peer = %name, "fake-freenet: peer has no lobby key, skipping delivery");
            continue;
        };
        let Some(state_bytes) = merged_states.get(key) else {
            warn!(target: "testing", peer = %name, key = %key, "fake-freenet: no lobby for key, skipping delivery");
            continue;
        };
        let lobby: discovery::Lobby = bincode::deserialize(state_bytes).unwrap_or_default();
        let rooms = lobby.len();
        let client = leyline_e2e_orchestrator::testing::harness::BrpClient::new(*port);
        let delivered = tokio::time::timeout(
            PEER_CALL_TIMEOUT,
            client.call::<Value>("freenet/deliver", serde_json::json!({ "lobby": lobby })),
        )
        .await;
        match delivered {
            Ok(Ok(_)) => {
                debug!(target: "testing", peer = %name, key = %key, rooms, "fake-freenet: delivered");
            }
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
    state.peer_keys = peer_keys;
    state.peers.retain(|(name, _)| {
        failures
            .get(name)
            .is_none_or(|count| *count < MAX_CONSECUTIVE_PEER_FAILURES)
    });
    state.peer_keys.retain(|name, _| {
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
    use serde_json::json;
    use std::net::{Ipv4Addr, TcpListener};

    use super::pump;
    use crate::discovery;
    use crate::testing;

    #[tokio::test]
    async fn test_usage() {
        let live = testing::BrpPeerServer::start(json!(testing::freenet_outbox_response(
            "token-a", "room-a", "peer-a"
        )))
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

    #[tokio::test]
    async fn an_idle_peer_still_gets_an_empty_lobby() {
        let idle = testing::BrpPeerServer::start(json!({
            "key": "token-a",
            "deltas": []
        }))
        .await
        .expect("start idle peer");
        let fake = testing::harness::FakeFreenet::new();
        fake.register_peer("idle", idle.port).await;
        let pumped = pump(&fake).await;
        assert!(pumped.is_ok(), "idle peer pump: {pumped:?}");

        let lobby = {
            let delivered = idle.delivered.lock().await;
            delivered.first().cloned().expect("idle peer got a lobby")
        };
        assert!(lobby.is_empty());
    }

    #[tokio::test]
    async fn a_peer_only_gets_the_lobby_of_its_own_token() {
        let first = testing::BrpPeerServer::start(json!(testing::freenet_outbox_response(
            "token-a", "room-a", "peer-a"
        )))
        .await
        .expect("start first peer");
        let second = testing::BrpPeerServer::start(json!(testing::freenet_outbox_response(
            "token-b", "room-b", "peer-b"
        )))
        .await
        .expect("start second peer");
        let fake = testing::harness::FakeFreenet::new();
        fake.register_peer("first", first.port).await;
        fake.register_peer("second", second.port).await;
        let pumped = pump(&fake).await;
        assert!(pumped.is_ok(), "pump delivers both tokens: {pumped:?}");

        let delivered_first = {
            let delivered = first.delivered.lock().await;
            delivered.first().cloned().expect("first got a lobby")
        };
        let delivered_second = {
            let delivered = second.delivered.lock().await;
            delivered.first().cloned().expect("second got a lobby")
        };
        assert!(delivered_first.contains_key(&discovery::RoomName::from("room-a")));
        assert!(!delivered_first.contains_key(&discovery::RoomName::from("room-b")));
        assert!(delivered_second.contains_key(&discovery::RoomName::from("room-b")));
        assert!(!delivered_second.contains_key(&discovery::RoomName::from("room-a")));
    }
}

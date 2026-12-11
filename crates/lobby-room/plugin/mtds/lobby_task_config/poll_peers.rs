use std::time::Duration;

use tokio::sync::mpsc::UnboundedSender;

use crate::discovery;

const NODE_STATUS_EVERY: u32 = 5;
const NODE_STATUS_HEARTBEAT: Duration = Duration::from_secs(30);

pub async fn poll_peers(
    state: &discovery::LobbyTaskConfig,
    peers_tx: UnboundedSender<Vec<leyline_freenet::FreenetPeer>>,
) {
    let mut client =
        leyline_freenet::Client::from_host_and_port_with_retry(&state.host, state.port).await;
    let mut interval = tokio::time::interval(discovery::TICK);
    let mut ticks = 0_u32;
    let mut last_seen: Option<leyline_freenet::NodeStatus> = None;
    let mut last_logged = std::time::Instant::now();
    loop {
        interval.tick().await;
        let Ok(peers) = client.connected_peers().await else {
            continue;
        };
        if peers_tx.send(peers).is_err() {
            return;
        }
        ticks = ticks.wrapping_add(1);
        if ticks.rem_euclid(NODE_STATUS_EVERY) != 0 {
            continue;
        }
        let Ok(node) = client.node_status().await else {
            continue;
        };
        let has_changed = last_seen.as_ref() != Some(&node);
        if has_changed || last_logged.elapsed() >= NODE_STATUS_HEARTBEAT {
            tracing::info!(
                target: "discovery",
                ring_peers = node.ring_peers,
                transport_peers = node.transport_peers,
                ring_location = ?node.ring_location,
                "freenet node status"
            );
            last_seen = Some(node);
            last_logged = std::time::Instant::now();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::poll_peers;

    use crate::discovery;
    use vocabulary;

    #[tokio::test(start_paused = true)]
    async fn test_usage() {
        let config = discovery::LobbyTaskConfig {
            host: "127.0.0.1".to_string(),
            port: 0,
            me: vocabulary::PeerId::from("me"),
            params: Vec::new(),
            discovery: discovery::Config::default(),
        };
        let (peers_tx, _peers_rx) = tokio::sync::mpsc::unbounded_channel();
        let outcome = tokio::time::timeout(
            std::time::Duration::from_secs(1),
            poll_peers(&config, peers_tx),
        )
        .await;
        assert!(
            outcome.is_err(),
            "poll_peers waits for a node before its first tick"
        );
    }
}

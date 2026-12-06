use crate::discovery;
use crate::freenet;
use crate::identity;

pub async fn run(
    config: &discovery::Config,
    endpoint: discovery::FreenetPort,
    ready: tokio::sync::oneshot::Receiver<identity::Peer>,
    target_rx: tokio::sync::watch::Receiver<Vec<discovery::state_machine::HeartbeatTarget>>,
    lobby_tx: tokio::sync::mpsc::UnboundedSender<discovery::Lobby>,
    peers_tx: tokio::sync::mpsc::UnboundedSender<Vec<freenet::FreenetPeer>>,
) {
    let Ok(ready) = ready.await else {
        return;
    };
    let freenet_config = discovery::LobbyTaskConfig {
        host: String::from("127.0.0.1"),
        port: *endpoint,
        me: ready.id.clone(),
        params: config.game.contract_params(),
        discovery: config.clone(),
    };
    freenet_config
        .spawn_lobby_tasks(discovery::LobbyTaskChannels {
            heartbeat_targets: target_rx,
            lobbies: lobby_tx,
            freenet_peers: peers_tx,
        })
        .await;
}

#[cfg(test)]
mod tests {
    use super::run;
    use crate::discovery;

    #[tokio::test(start_paused = true)]
    async fn test_usage() {
        let config = discovery::Config::default();
        let (_ready_tx, ready_rx) = tokio::sync::oneshot::channel();
        let (_target_tx, target_rx) = tokio::sync::watch::channel(Vec::new());
        let (lobby_tx, _lobby_rx) = tokio::sync::mpsc::unbounded_channel();
        let (peers_tx, _peers_rx) = tokio::sync::mpsc::unbounded_channel();
        let outcome = tokio::time::timeout(
            std::time::Duration::from_secs(1),
            run(
                &config,
                discovery::FreenetPort(0),
                ready_rx,
                target_rx,
                lobby_tx,
                peers_tx,
            ),
        )
        .await;
        assert!(
            outcome.is_err(),
            "run waits for a ready swarm before starting the lobby tasks"
        );
    }
}

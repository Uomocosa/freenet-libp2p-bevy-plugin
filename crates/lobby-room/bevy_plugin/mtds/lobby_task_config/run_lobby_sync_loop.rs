use tokio::sync::mpsc::UnboundedSender;
use tokio::sync::watch::Receiver;
use tokio::time::Instant;

use crate::discovery;
use crate::freenet;
use crate::time;

pub async fn run_lobby_sync_loop(
    state: &discovery::LobbyTaskConfig,
    mut subscription: discovery::LobbyContractSubscription,
    mut target: Receiver<Vec<discovery::state_machine::HeartbeatTarget>>,
    lobbies_tx: UnboundedSender<discovery::Lobby>,
) {
    let mut interval = tokio::time::interval(discovery::TICK);
    let mut last_sent: Option<discovery::Lobby> = None;
    let mut last_refresh: Option<Instant> = None;
    let mut resubscribe_gate = discovery::ResubscribeGate::default();
    let mut last_publish: Option<Instant> = None;
    tracing::info!(target: "discovery", me = %state.me, "discovery lobby sync loop started");
    loop {
        tokio::select! {
            _ = interval.tick() => {}
            changed = target.changed() => {
                if changed.is_err() {
                    tracing::info!(target: "discovery", me = %state.me, "discovery lobby sync loop stopped: target channel closed");
                    return;
                }
                last_publish = None;
            }
        }
        let now = Instant::now();
        let mut lobby = match subscription.poll().await {
            Ok(lobby) => Some(lobby),
            Err(error) => {
                tracing::debug!(target: "discovery", error = ?error, "discovery lobby subscription poll failed");
                None
            }
        };
        resubscribe_gate.heal_replica_split(&mut subscription, now);
        if discovery::LobbyTaskConfig::is_due(last_refresh, now, discovery::LOBBY_REFRESH) {
            let budget = freenet::REQUEST_TIMEOUT;
            let started_refresh = Instant::now();
            match tokio::time::timeout(budget, subscription.refresh()).await {
                Ok(Ok(fresh)) => {
                    tracing::debug!(
                        target: "discovery",
                        rooms = fresh.len(),
                        elapsed_ms = started_refresh.elapsed().as_millis(),
                        "lobby refresh ok"
                    );
                    lobby = Some(fresh);
                }
                Ok(Err(error)) => tracing::warn!(
                    target: "discovery",
                    ?error,
                    "lobby refresh failed"
                ),
                Err(_) => tracing::warn!(
                    target: "discovery",
                    budget_ms = budget.as_millis(),
                    "lobby refresh timed out"
                ),
            }
            last_refresh = Some(now);
        }
        if let Some(lobby) = lobby
            && last_sent.as_ref() != Some(&lobby)
        {
            tracing::info!(target: "discovery", rooms = lobby.len(), "lobby changed");
            last_sent = Some(lobby.clone());
            if lobbies_tx.send(lobby).is_err() {
                tracing::debug!(target: "discovery", me = %state.me, "discovery lobby sync loop stopped: lobbies channel closed");
                return;
            }
        }
        let current = target.borrow_and_update().clone();
        if discovery::LobbyTaskConfig::is_due(
            last_publish,
            now,
            state.discovery.lease.interval_between_heartbeats,
        ) {
            for current in current {
                let room = current.room.clone();
                let lobby = current.build_lobby_delta(
                    &state.me,
                    state.discovery.room_size,
                    time::UnixTime::now(),
                );
                match subscription.publish_heartbeat(&lobby) {
                    Ok(()) => {
                        tracing::info!(target: "discovery", ?room, "lobby heartbeat published");
                    }
                    Err(e) => {
                        tracing::warn!(target: "discovery", ?room, error = ?e, "lobby heartbeat publish failed");
                    }
                }
            }
            last_publish = Some(now);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::run_lobby_sync_loop;
    use crate::testing;

    #[tokio::test(start_paused = true)]
    async fn test_usage() {
        let config = testing::lobby_task_config("me");
        let (write, mut write_rx) = tokio::sync::mpsc::unbounded_channel();
        let (read_tx, read) = tokio::sync::mpsc::unbounded_channel();
        drop(read_tx);
        let subscription = testing::lobby_subscription(write, read);
        let (_target_tx, target_rx) = tokio::sync::watch::channel(Vec::new());
        let (lobbies_tx, _lobbies_rx) = tokio::sync::mpsc::unbounded_channel();
        let subscribes = {
            let _ = tokio::time::timeout(
                std::time::Duration::from_secs(9),
                run_lobby_sync_loop(&config, subscription, target_rx, lobbies_tx),
            )
            .await;
            testing::subscribes_sent(&mut write_rx)
        };
        assert_eq!(subscribes, 1);
    }

    #[tokio::test(start_paused = true)]
    async fn resubscribe_waits_out_the_backoff_while_unanswered() {
        let config = testing::lobby_task_config("me");
        let (write, mut write_rx) = tokio::sync::mpsc::unbounded_channel();
        let (read_tx, read) = tokio::sync::mpsc::unbounded_channel();
        drop(read_tx);
        let subscription = testing::lobby_subscription(write, read);
        let (_target_tx, target_rx) = tokio::sync::watch::channel(Vec::new());
        let (lobbies_tx, _lobbies_rx) = tokio::sync::mpsc::unbounded_channel();
        let handle = tokio::spawn(async move {
            run_lobby_sync_loop(&config, subscription, target_rx, lobbies_tx).await;
        });
        tokio::task::yield_now().await;
        testing::drive_virtual_seconds(9).await;
        assert_eq!(testing::subscribes_sent(&mut write_rx), 1);
        testing::drive_virtual_seconds(36).await;
        assert_eq!(testing::subscribes_sent(&mut write_rx), 2);
        handle.abort();
    }
}

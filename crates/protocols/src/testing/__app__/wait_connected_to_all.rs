use std::time::Duration;

use crate::testing;
use vocabulary;

pub async fn wait_connected_to_all<Payload: vocabulary::GamePayload>(
    node: &mut testing::Node<Payload>,
    peers: &[vocabulary::PeerId],
) -> bool {
    let Some(deadline) = std::time::Instant::now().checked_add(Duration::from_secs(10)) else {
        return false;
    };
    let mut seen: Vec<vocabulary::PeerId> = Vec::new();
    while seen.len() < peers.len() {
        let remaining = deadline.saturating_duration_since(std::time::Instant::now());
        let event = testing::wait_for_message(&mut node.events, remaining, |event| {
            matches!(
                event,
                vocabulary::Incoming::Net(vocabulary::NetEvent::PeerConnected(id)) if peers.contains(id)
            )
        })
        .await;
        let Some(vocabulary::Incoming::Net(vocabulary::NetEvent::PeerConnected(id))) = event else {
            return false;
        };
        if !seen.contains(&id) {
            seen.push(id);
        }
    }
    true
}

#[cfg(test)]
mod tests {

    use crate::testing;
    use vocabulary;

    use super::wait_connected_to_all;

    #[tokio::test]
    async fn test_usage() {
        let (commands, _command_rx) = tokio::sync::mpsc::unbounded_channel();
        let (event_tx, events) = tokio::sync::mpsc::unbounded_channel();
        let handle = tokio::spawn(async {});
        let mut node = testing::Node::<testing::DummyMessage> {
            commands,
            events,
            handle,
        };
        event_tx
            .send(vocabulary::Incoming::Net(
                vocabulary::NetEvent::PeerConnected(vocabulary::PeerId::from("a")),
            ))
            .expect("send");
        assert!(wait_connected_to_all(&mut node, &[vocabulary::PeerId::from("a")]).await);
        node.handle.abort();
    }
}

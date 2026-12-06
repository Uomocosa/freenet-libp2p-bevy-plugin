use std::time::Duration;

use bevy::prelude::App;

use crate::identity;
use crate::p2p;
use crate::testing;

#[must_use]
pub fn connect_and_seed_kad(
    app: &mut App,
    peer: &identity::Peer,
    rounds: usize,
    settle: Duration,
) -> bool {
    let mut events = testing::libp2p_event_cursor(app);
    {
        let mut link = app.world_mut().resource_mut::<p2p::Link<u8>>();
        link.send(p2p::Command::Net(p2p::Libp2pCommand::AddKadPeer(
            peer.clone(),
        )));
        link.send(p2p::Command::Net(p2p::Libp2pCommand::Dial(peer.clone())));
    }
    testing::wait_connected(app, &mut events, &peer.id, rounds, settle)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use crate::p2p;
    use crate::testing;

    use super::connect_and_seed_kad;

    #[test]
    fn test_usage() {
        let mut app = testing::TestApp::new();
        app.add_message::<p2p::Libp2pEvent>();
        let (commands, mut command_receiver) = tokio::sync::mpsc::unbounded_channel();
        let (_events, event_receiver) = tokio::sync::mpsc::unbounded_channel();
        let (libp2p_tx, _libp2p_rx) = tokio::sync::mpsc::unbounded_channel();
        app.insert_resource(p2p::Link::<u8>(Box::new(p2p::TokioLink {
            commands,
            events: std::sync::Mutex::new(Some(event_receiver)),
            _libp2p_command_sender_keepalive: libp2p_tx,
        })));
        let peer = testing::peer("a", &[]);
        assert!(!connect_and_seed_kad(&mut app, &peer, 1, Duration::ZERO));
        assert!(matches!(
            command_receiver.try_recv(),
            Ok(p2p::Command::Net(p2p::Libp2pCommand::AddKadPeer(got))) if got.id == peer.id
        ));
        assert!(matches!(
            command_receiver.try_recv(),
            Ok(p2p::Command::Net(p2p::Libp2pCommand::Dial(got))) if got.id == peer.id
        ));
    }
}

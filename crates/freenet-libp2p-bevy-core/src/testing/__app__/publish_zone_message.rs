use bevy::prelude::App;

use crate::identity;
use crate::p2p;

pub fn publish_zone_message(app: &mut App, topic: &identity::Topic, data: &[u8]) {
    app.world_mut()
        .resource_mut::<p2p::Link<u8>>()
        .send(p2p::Command::Net(p2p::Libp2pCommand::Publish {
            topic: topic.clone(),
            data: data.to_vec(),
        }));
}

#[cfg(test)]
mod tests {
    use crate::identity;
    use crate::p2p;
    use crate::testing;

    use super::publish_zone_message;

    #[test]
    fn test_usage() {
        let mut app = testing::TestApp::new();
        let (commands, mut command_receiver) = tokio::sync::mpsc::unbounded_channel();
        let (_events, event_receiver) = tokio::sync::mpsc::unbounded_channel();
        let (libp2p_tx, _libp2p_rx) = tokio::sync::mpsc::unbounded_channel();
        app.insert_resource(p2p::Link::<u8>(Box::new(p2p::TokioLink {
            commands,
            events: std::sync::Mutex::new(Some(event_receiver)),
            _libp2p_command_sender_keepalive: libp2p_tx,
        })));
        let topic = identity::Topic::from("topic");
        publish_zone_message(&mut app, &topic, &[7]);
        assert!(matches!(
            command_receiver.try_recv(),
            Ok(p2p::Command::Net(p2p::Libp2pCommand::Publish { topic: got, data })) if got == topic && data == vec![7]
        ));
    }
}

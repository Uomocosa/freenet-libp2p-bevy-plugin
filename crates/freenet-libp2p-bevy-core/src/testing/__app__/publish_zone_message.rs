use bevy::prelude::App;

use crate::identity;
use crate::p2p;

pub fn publish_zone_message(app: &mut App, topic: &identity::Topic, data: &[u8]) {
    app.world_mut()
        .resource_mut::<p2p::Link<u8>>()
        .send(p2p::Command::Net(p2p::NetCommand::Publish {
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
        let mut link = testing::CaptureLink::<u8>::default();
        app.insert_resource(p2p::Link::<u8>(Box::new(link.clone())));
        let topic = identity::Topic::from("topic");
        publish_zone_message(&mut app, &topic, &[7]);
        assert!(matches!(
            link.take_outbox().as_slice(),
            [p2p::Command::Net(p2p::NetCommand::Publish { topic: got, data })] if got == &topic && data.as_slice() == [7]
        ));
    }
}

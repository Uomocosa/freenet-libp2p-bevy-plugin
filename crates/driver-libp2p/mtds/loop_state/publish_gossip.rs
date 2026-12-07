use libp2p::gossipsub;

use crate::swarm;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;

pub fn publish_gossip<Payload: p2p::traits::Message>(
    state: &mut swarm::LoopState<Payload>,
    topic: &identity::Topic,
    data: Vec<u8>,
) {
    let topic = gossipsub::IdentTopic::new(topic.as_str());
    let subscribed_peers = state
        .swarm
        .behaviour()
        .gossipsub
        .all_peers()
        .filter(|(_, topics)| topics.iter().any(|subscribed| **subscribed == topic.hash()))
        .count();
    tracing::debug!(target: "p2p", topic = %topic, subscribed_peers, "p2p gossip publish");
    if let Err(error) = state.swarm.behaviour_mut().gossipsub.publish(topic, data) {
        state
            .event_tx
            .send(p2p::Event::Error(format!("gossip publish: {error}")))
            .ok();
    }
}

#[cfg(test)]
mod tests {
    use super::publish_gossip;
    use crate::testing;
    use freenet_libp2p_bevy_core::identity;
    use freenet_libp2p_bevy_core::p2p;

    #[tokio::test]
    async fn test_usage() {
        let (mut state, mut rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let result = {
            publish_gossip(&mut state, &identity::Topic::from("global/topic"), vec![1]);
            rx.try_recv()
        };
        assert!(matches!(
            result,
            Ok(p2p::Event::Error(message)) if message.starts_with("gossip publish")
        ));
    }
}

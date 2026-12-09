use crate::swarm;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;
use libp2p::gossipsub;

pub fn subscribe_gossip<Payload: p2p::traits::Message>(
    state: &mut swarm::LoopState<Payload>,
    topic: &identity::Topic,
) {
    match state.held_topics.hold(topic, ()) {
        p2p::Held::First => {
            if let Err(error) = state
                .swarm
                .behaviour_mut()
                .gossipsub
                .subscribe(&gossipsub::IdentTopic::new(topic.as_str()))
            {
                state.held_topics.release(topic, ());
                tracing::warn!(target: "p2p", %topic, %error, "p2p topic subscribe failed");
            }
        }
        p2p::Held::Again { holds } => {
            tracing::debug!(target: "p2p", %topic, holds, "p2p topic already subscribed");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::subscribe_gossip;

    use crate::testing;
    use freenet_libp2p_bevy_core::identity;
    use libp2p::gossipsub::IdentTopic;

    #[tokio::test]
    async fn test_usage() {
        let (mut state, _rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let topic = identity::Topic::from("global/topic");
        let hash = IdentTopic::new(topic.as_str()).hash();
        subscribe_gossip(&mut state, &topic);
        assert!(
            state
                .swarm
                .behaviour()
                .gossipsub
                .topics()
                .any(|t| *t == hash)
        );
    }
}

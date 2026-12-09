use crate::swarm;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;
use libp2p::gossipsub;

pub fn unsubscribe_gossip<Payload: p2p::traits::Message>(
    state: &mut swarm::LoopState<Payload>,
    topic: &identity::Topic,
) {
    match state.held_topics.release(topic, ()) {
        p2p::Released::Last => {
            state
                .swarm
                .behaviour_mut()
                .gossipsub
                .unsubscribe(&gossipsub::IdentTopic::new(topic.as_str()));
            tracing::info!(target: "p2p", %topic, "p2p topic unsubscribed");
        }
        p2p::Released::StillHeld { holds } => {
            tracing::debug!(target: "p2p", %topic, holds, "p2p topic still held");
        }
        p2p::Released::NotHeld => {
            tracing::warn!(target: "p2p", %topic, "p2p unsubscribe without subscribe");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::unsubscribe_gossip;

    use crate::testing;
    use freenet_libp2p_bevy_core::identity;
    use freenet_libp2p_bevy_core::p2p;
    use libp2p::gossipsub::IdentTopic;

    #[tokio::test]
    async fn test_usage() {
        let (mut state, _rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let topic = identity::Topic::from("global/topic");
        let hash = IdentTopic::new(topic.as_str()).hash();
        state.dispatch_net_command(p2p::NetCommand::Subscribe {
            topic: topic.clone(),
        });
        unsubscribe_gossip(&mut state, &topic);
        assert!(
            !state
                .swarm
                .behaviour()
                .gossipsub
                .topics()
                .any(|t| *t == hash)
        );
    }
}

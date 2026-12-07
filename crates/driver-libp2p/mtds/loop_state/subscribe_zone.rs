use crate::swarm;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;
use libp2p::gossipsub;

pub fn subscribe_zone<Payload: p2p::traits::Message>(
    state: &mut swarm::LoopState<Payload>,
    zone: identity::ZoneName,
) {
    let topic = state.subscriptions.zone_topic(&zone);
    match state
        .swarm
        .behaviour_mut()
        .gossipsub
        .subscribe(&gossipsub::IdentTopic::new(topic.as_str()))
    {
        Ok(_) => {
            tracing::info!(target: "p2p", zone = %zone.as_str(), "p2p zone subscribed");
            state.subscriptions.register(&topic, zone);
        }
        Err(error) => {
            state
                .event_tx
                .send(p2p::Event::Error(format!(
                    "zone subscribe {}: {error}",
                    zone.as_str()
                )))
                .ok();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::subscribe_zone;

    use crate::testing;
    use freenet_libp2p_bevy_core::identity;

    #[tokio::test]
    async fn test_usage() {
        let (mut state, _rx) = testing::loop_state::<u32>().expect("swarm loop state");
        subscribe_zone(&mut state, identity::ZoneName::from("zone-a"));
        assert!(state.subscriptions.joined.restricted().is_some());
    }
}

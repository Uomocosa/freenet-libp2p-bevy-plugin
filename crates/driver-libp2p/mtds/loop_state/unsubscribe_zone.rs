use crate::swarm;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;
use libp2p::gossipsub;

pub fn unsubscribe_zone<Payload: p2p::traits::Message>(
    state: &mut swarm::LoopState<Payload>,
    zone: &identity::ZoneName,
) {
    let topic = state.subscriptions.zone_topic(zone);
    state.subscriptions.unregister(&topic);
    if state.subscriptions.zone(&topic).is_none() {
        let _ = state
            .swarm
            .behaviour_mut()
            .gossipsub
            .unsubscribe(&gossipsub::IdentTopic::new(topic.as_str()));
    }
    tracing::info!(target: "p2p", zone = %zone.as_str(), "p2p zone unsubscribed");
}

#[cfg(test)]
mod tests {
    use super::unsubscribe_zone;

    use crate::testing;
    use freenet_libp2p_bevy_core::identity;

    #[tokio::test]
    async fn test_usage() {
        let (mut state, _rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let zone = identity::ZoneName::from("zone-a");
        state.subscribe_zone(zone.clone());
        unsubscribe_zone(&mut state, &zone);
        assert!(state.subscriptions.joined.restricted().is_none());
    }
}

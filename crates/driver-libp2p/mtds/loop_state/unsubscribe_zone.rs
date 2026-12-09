use crate::swarm;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;
use libp2p::gossipsub;

pub fn unsubscribe_zone<Payload: p2p::traits::Message>(
    state: &mut swarm::LoopState<Payload>,
    zone: &identity::ZoneName,
) {
    let topic = state.subscriptions.zone_topic(zone);
    match state.subscriptions.release(zone, p2p::ZoneHolder::Member) {
        p2p::Released::Last => {
            if !state
                .swarm
                .behaviour_mut()
                .gossipsub
                .unsubscribe(&gossipsub::IdentTopic::new(topic.as_str()))
            {
                tracing::debug!(target: "p2p", zone = %zone.as_str(), "p2p zone unsubscribe was no-op");
            }
            tracing::info!(target: "p2p", zone = %zone.as_str(), "p2p zone unsubscribed");
        }
        p2p::Released::StillHeld { holds } => {
            tracing::debug!(target: "p2p", zone = %zone.as_str(), holds, "p2p zone still held");
        }
        p2p::Released::NotHeld => {
            tracing::warn!(target: "p2p", zone = %zone.as_str(), "p2p zone was not held");
        }
    }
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
        assert!(state.subscriptions.joined().next().is_none());
    }
}

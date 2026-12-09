use crate::swarm;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;
use libp2p::gossipsub;

pub fn unwatch_zone<Payload: p2p::traits::Message>(
    state: &mut swarm::LoopState<Payload>,
    zone: &identity::ZoneName,
) {
    let topic = state.subscriptions.zone_topic(zone);
    match state
        .subscriptions
        .release(zone, p2p::ZoneHolder::Spectator)
    {
        p2p::Released::Last => {
            if !state
                .swarm
                .behaviour_mut()
                .gossipsub
                .unsubscribe(&gossipsub::IdentTopic::new(topic.as_str()))
            {
                tracing::debug!(target: "p2p", zone = %zone.as_str(), "p2p zone unwatch was no-op");
            }
            tracing::info!(target: "p2p", zone = %zone.as_str(), "p2p zone unwatched");
        }
        p2p::Released::StillHeld { holds } => {
            tracing::debug!(target: "p2p", zone = %zone.as_str(), holds, "p2p zone still watched");
        }
        p2p::Released::NotHeld => {
            tracing::warn!(target: "p2p", zone = %zone.as_str(), "p2p zone was not watched");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::unwatch_zone;

    use crate::testing;
    use freenet_libp2p_bevy_core::identity;

    #[tokio::test]
    async fn test_usage() {
        let (mut state, _rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let zone = identity::ZoneName::from("zone-a");
        state.watch_zone(zone.clone());
        unwatch_zone(&mut state, &zone);
        let topic = state.subscriptions.zone_topic(&zone);
        assert_eq!(state.subscriptions.zone(&topic), None);
    }

    #[tokio::test]
    async fn a_second_watcher_keeps_the_zone_topic() {
        let (mut state, _rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let zone = identity::ZoneName::from("zone-a");
        let topic = state.subscriptions.zone_topic(&zone);
        state.watch_zone(zone.clone());
        state.watch_zone(zone.clone());
        unwatch_zone(&mut state, &zone);
        assert_eq!(state.subscriptions.zone(&topic), Some(&zone));
        unwatch_zone(&mut state, &zone);
        assert_eq!(state.subscriptions.zone(&topic), None);
    }

    #[tokio::test]
    async fn unwatching_an_unknown_zone_keeps_the_topic_gone() {
        let (mut state, _rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let zone = identity::ZoneName::from("zone-a");
        let topic = state.subscriptions.zone_topic(&zone);
        unwatch_zone(&mut state, &zone);
        assert_eq!(state.subscriptions.zone(&topic), None);
        assert!(state.subscriptions.held.is_empty());
    }
}

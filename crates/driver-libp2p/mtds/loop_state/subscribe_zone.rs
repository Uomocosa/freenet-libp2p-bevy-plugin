use crate::swarm;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;
use libp2p::gossipsub;

pub fn subscribe_zone<Payload: p2p::traits::Message>(
    state: &mut swarm::LoopState<Payload>,
    zone: identity::ZoneName,
) {
    let held_zone = zone;
    match state
        .subscriptions
        .hold(held_zone.clone(), p2p::ZoneHolder::Member)
    {
        p2p::Held::First => {
            let topic = state.subscriptions.zone_topic(&held_zone);
            match state
                .swarm
                .behaviour_mut()
                .gossipsub
                .subscribe(&gossipsub::IdentTopic::new(topic.as_str()))
            {
                Ok(_) => {
                    tracing::info!(target: "p2p", zone = %held_zone.as_str(), "p2p zone subscribed");
                }
                Err(error) => {
                    tracing::warn!(target: "p2p", zone = %held_zone.as_str(), error = %error, "p2p zone subscribe failed");
                    state
                        .subscriptions
                        .release(&held_zone, p2p::ZoneHolder::Member);
                    if state
                        .event_tx
                        .send(p2p::Event::Error(format!(
                            "zone subscribe {}: {error}",
                            held_zone.as_str()
                        )))
                        .is_err()
                    {
                        tracing::warn!(
                            target: "p2p",
                            zone = %held_zone.as_str(),
                            dropped = "zone subscribe error",
                            "p2p event channel closed"
                        );
                    }
                }
            }
        }
        p2p::Held::Again { holds } => {
            tracing::debug!(target: "p2p", zone = %held_zone.as_str(), holds, "p2p zone already subscribed");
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
        assert!(state.subscriptions.joined().next().is_some());
    }
}

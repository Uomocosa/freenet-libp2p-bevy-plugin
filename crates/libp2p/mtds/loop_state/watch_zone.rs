use crate::swarm;
use leyline_protocols::p2p;
use libp2p::gossipsub;
use vocabulary;

pub fn watch_zone<Payload: vocabulary::GamePayload>(
    state: &mut swarm::LoopState<Payload>,
    zone: vocabulary::ZoneName,
) {
    let held_zone = zone;
    match state
        .subscriptions
        .hold(held_zone.clone(), p2p::ZoneHolder::Spectator)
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
                    tracing::info!(target: "p2p", zone = %held_zone.as_str(), "p2p zone watched");
                }
                Err(error) => {
                    tracing::warn!(target: "p2p", zone = %held_zone.as_str(), error = %error, "p2p zone watch failed");
                    state
                        .subscriptions
                        .release(&held_zone, p2p::ZoneHolder::Spectator);
                    if state
                        .event_tx
                        .send(vocabulary::Incoming::Error(format!(
                            "zone watch {}: {error}",
                            held_zone.as_str()
                        )))
                        .is_err()
                    {
                        tracing::warn!(
                            target: "p2p",
                            zone = %held_zone.as_str(),
                            dropped = "zone watch error",
                            "p2p event channel closed"
                        );
                    }
                }
            }
        }
        p2p::Held::Again { holds } => {
            tracing::debug!(target: "p2p", zone = %held_zone.as_str(), holds, "p2p zone already watched");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::watch_zone;

    use crate::testing;
    use vocabulary;

    #[tokio::test]
    async fn test_usage() {
        let (mut state, _rx) = testing::loop_state::<u32>().expect("swarm loop state");
        let zone = vocabulary::ZoneName::from("zone-a");
        watch_zone(&mut state, zone.clone());
        let topic = state.subscriptions.zone_topic(&zone);
        assert_eq!(state.subscriptions.zone(&topic), Some(&zone));
        assert!(state.subscriptions.joined().next().is_none());
    }
}

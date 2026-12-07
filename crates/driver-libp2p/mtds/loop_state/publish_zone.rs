use crate::plugin;
use crate::swarm;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;

pub fn publish_zone<Payload: p2p::traits::Message>(
    state: &mut swarm::LoopState<Payload>,
    config: &plugin::GossipsubConfig,
    zone: &identity::ZoneName,
    payload: &Payload,
) {
    let Ok(data) = bincode::serialize(payload) else {
        state
            .event_tx
            .send(p2p::Event::Error(format!(
                "zone publish {}: encode failed",
                zone.as_str()
            )))
            .ok();
        return;
    };
    if data.len() > config.max_transmit_size {
        state
            .event_tx
            .send(p2p::Event::Error(format!(
                "zone publish {}: payload {} bytes exceeds limit {}",
                zone.as_str(),
                data.len(),
                config.max_transmit_size
            )))
            .ok();
        return;
    }
    let topic = libp2p::gossipsub::IdentTopic::new(
        identity::Topic::from_zone(&state.subscriptions.game, zone).as_str(),
    );
    if let Err(error) = state.swarm.behaviour_mut().gossipsub.publish(topic, data) {
        state
            .event_tx
            .send(p2p::Event::Error(format!(
                "zone publish {}: {error}",
                zone.as_str()
            )))
            .ok();
    }
}

#[cfg(test)]
mod tests {
    use super::publish_zone;
    use crate::plugin;
    use crate::testing;
    use freenet_libp2p_bevy_core::identity;
    use freenet_libp2p_bevy_core::p2p;

    #[tokio::test]
    async fn test_usage() {
        let (mut state, mut rx) = testing::loop_state::<Vec<u8>>().expect("swarm loop state");
        let config = plugin::GossipsubConfig::default();
        let zone = identity::ZoneName::from("zone-a");
        let published = {
            publish_zone(&mut state, &config, &zone, &vec![0; 70_000]);
            rx.try_recv()
        };
        let Ok(p2p::Event::Error(message)) = published else {
            panic!("expected an error event");
        };
        assert!(message.contains("exceeds limit"));
    }
}

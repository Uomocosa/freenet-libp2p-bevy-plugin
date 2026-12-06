use libp2p::gossipsub;

use crate::p2p;

pub fn server_event<Payload: p2p::traits::Message>(
    subscriptions: &p2p::swarm_loop::ZoneSubscriptions,
    event: p2p::Libp2pEvent,
) -> p2p::Event<Payload> {
    if let p2p::Libp2pEvent::Gossip { topic, from, data } = event {
        let hash = gossipsub::IdentTopic::new(topic.as_str()).hash();
        if let Some(zone) = subscriptions.zone(&hash) {
            match bincode::deserialize::<Payload>(&data) {
                Ok(payload) => p2p::Event::ZoneMessage {
                    zone: zone.clone(),
                    from,
                    payload,
                },
                Err(error) => p2p::Event::Error(format!("zone payload decode failed: {error}")),
            }
        } else {
            p2p::Event::Libp2p(p2p::Libp2pEvent::Gossip { topic, from, data })
        }
    } else {
        p2p::Event::Libp2p(event)
    }
}

#[cfg(test)]
mod tests {
    use super::server_event;
    use crate::identity;
    use crate::p2p;
    use crate::testing;

    #[test]
    fn test_usage() {
        let game = identity::GameId::from("game");
        let zone = identity::ZoneName::from("zone-a");
        let mut subscriptions = testing::zone_subscriptions("game");
        subscriptions.register(&subscriptions.zone_topic(&zone), zone.clone());
        let topic = identity::Topic::from_zone(&game, &zone);
        let event = server_event::<testing::DummyMessage>(
            &subscriptions,
            p2p::Libp2pEvent::Gossip {
                topic,
                from: identity::PeerId::from("a"),
                data: bincode::serialize(&testing::DummyMessage(7)).expect("encode"),
            },
        );
        assert!(matches!(
            event,
            p2p::Event::ZoneMessage { zone: seen, payload, .. }
                if seen == zone && payload == testing::DummyMessage(7)
        ));
    }
}

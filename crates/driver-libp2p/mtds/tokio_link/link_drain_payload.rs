use crate::swarm;
use freenet_libp2p_bevy_core::p2p;

pub fn link_drain_payload<Payload: p2p::traits::Message>(
    link: &swarm::TokioLink<Payload>,
) -> Vec<p2p::Event<Payload>> {
    let Ok(mut guard) = link.events.lock() else {
        return Vec::new();
    };
    let Some(events) = guard.as_mut() else {
        return Vec::new();
    };
    let mut drained = Vec::new();
    while let Ok(event) = events.try_recv() {
        drained.push(event);
    }
    drained
}

#[cfg(test)]
mod tests {
    use freenet_libp2p_bevy_core::p2p;

    use super::link_drain_payload;
    use crate::swarm;

    #[test]
    fn test_usage() {
        let (commands, _receiver) = tokio::sync::mpsc::unbounded_channel();
        let (sent, events) = tokio::sync::mpsc::unbounded_channel::<p2p::Event<()>>();
        let link = swarm::TokioLink {
            commands,
            events: std::sync::Mutex::new(Some(events)),
        };
        sent.send(p2p::Event::Error("boom".to_string())).ok();
        let drained = link_drain_payload(&link);
        assert_eq!(drained.len(), 1);
    }
}

use crate::swarm;
use vocabulary;

pub fn mailbox_drain_payload<Payload: vocabulary::GamePayload>(
    mailbox: &swarm::TokioMailbox<Payload>,
) -> Vec<vocabulary::Incoming<Payload>> {
    let Ok(mut guard) = mailbox.events.lock() else {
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

    use super::mailbox_drain_payload;
    use crate::swarm;

    #[test]
    fn test_usage() {
        let (commands, _receiver) = tokio::sync::mpsc::unbounded_channel();
        let (sent, events) = tokio::sync::mpsc::unbounded_channel::<vocabulary::Incoming<()>>();
        let mailbox = swarm::TokioMailbox {
            commands,
            events: std::sync::Mutex::new(Some(events)),
        };
        sent.send(vocabulary::Incoming::Error("boom".to_string()))
            .ok();
        let drained = mailbox_drain_payload(&mailbox);
        assert_eq!(drained.len(), 1);
    }
}

use crate::p2p;
use crate::testing;

pub fn drain_commands<Payload: p2p::traits::Message>(
    endpoint: &mut testing::PeerEndpoint<Payload>,
) -> (Vec<p2p::Command<Payload>>, Vec<p2p::Libp2pCommand>) {
    let mut commands = Vec::new();
    while let Ok(command) = endpoint.ends.commands.try_recv() {
        commands.push(command);
    }
    let mut libp2p_commands = Vec::new();
    while let Ok(command) = endpoint.ends.libp2p_commands.try_recv() {
        libp2p_commands.push(command);
    }
    (commands, libp2p_commands)
}

#[cfg(test)]
mod tests {
    use super::drain_commands;
    use crate::identity;
    use crate::p2p;
    use crate::testing;

    #[test]
    fn test_usage() {
        let slot = testing::EndpointSlot::<testing::DummyMessage>::default();
        let (command_tx, command_rx) = tokio::sync::mpsc::unbounded_channel();
        let (libp2p_tx, libp2p_rx) = tokio::sync::mpsc::unbounded_channel();
        let (events, _events_rx) = tokio::sync::mpsc::unbounded_channel();
        *slot.lock().unwrap() = Some(p2p::DriverEnds {
            commands: command_rx,
            libp2p_commands: libp2p_rx,
            events,
            game: identity::GameId::from("game"),
        });
        let mut endpoint =
            testing::PeerEndpoint::try_from_slot(&slot, testing::peer("a", &[])).expect("endpoint");
        command_tx
            .send(p2p::Command::Net(p2p::Libp2pCommand::MeasureHistoryStore))
            .unwrap();
        libp2p_tx
            .send(p2p::Libp2pCommand::MeasureHistoryStore)
            .unwrap();
        let (commands, libp2p_commands) = drain_commands(&mut endpoint);
        assert!(matches!(commands.as_slice(), [p2p::Command::Net(_)]));
        assert_eq!(
            libp2p_commands,
            vec![p2p::Libp2pCommand::MeasureHistoryStore]
        );
    }
}

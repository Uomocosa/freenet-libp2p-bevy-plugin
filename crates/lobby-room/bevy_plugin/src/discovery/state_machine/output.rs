use crate::discovery;
use crate::p2p;

impl From<&discovery::state_machine::Output> for Option<p2p::NetCommand> {
    fn from(output: &discovery::state_machine::Output) -> Self {
        match output {
            discovery::state_machine::Output::NetCommand(command) => Some(command.clone()),
            discovery::state_machine::Output::Notify(_) => None,
        }
    }
}

impl From<&discovery::state_machine::Output> for Option<discovery::Event> {
    fn from(output: &discovery::state_machine::Output) -> Self {
        match output {
            discovery::state_machine::Output::Notify(event) => Some(event.clone()),
            discovery::state_machine::Output::NetCommand(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::discovery;
    use crate::discovery::state_machine::Output;
    use crate::p2p;

    #[test]
    fn test_usage() {
        let notify = Output::Notify(discovery::Event::LobbyUpdated);
        assert_eq!(
            Option::<discovery::Event>::from(&notify),
            Some(discovery::Event::LobbyUpdated)
        );
        let command = Output::NetCommand(p2p::NetCommand::MeasureHistoryStore);
        assert_eq!(Option::<discovery::Event>::from(&command), None);
    }

    #[test]
    fn net_command_outputs_forward_their_command() {
        let command = Output::NetCommand(p2p::NetCommand::MeasureHistoryStore);
        assert_eq!(
            Option::<p2p::NetCommand>::from(&command),
            Some(p2p::NetCommand::MeasureHistoryStore)
        );
        let notify = Output::Notify(discovery::Event::LobbyUpdated);
        assert_eq!(Option::<p2p::NetCommand>::from(&notify), None);
    }
}

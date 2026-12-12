use crate::discovery;
use vocabulary;

impl From<&discovery::state_machine::Output> for Option<vocabulary::NetCommand> {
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
    use vocabulary;

    #[test]
    fn test_usage() {
        let notify = Output::Notify(discovery::Event::LobbyUpdated);
        assert_eq!(
            Option::<discovery::Event>::from(&notify),
            Some(discovery::Event::LobbyUpdated)
        );
        let command = Output::NetCommand(vocabulary::NetCommand::MeasureHistoryStore);
        assert_eq!(Option::<discovery::Event>::from(&command), None);
    }

    #[test]
    fn net_command_outputs_forward_their_command() {
        let command = Output::NetCommand(vocabulary::NetCommand::MeasureHistoryStore);
        assert_eq!(
            Option::<vocabulary::NetCommand>::from(&command),
            Some(vocabulary::NetCommand::MeasureHistoryStore)
        );
        let notify = Output::Notify(discovery::Event::LobbyUpdated);
        assert_eq!(Option::<vocabulary::NetCommand>::from(&notify), None);
    }
}

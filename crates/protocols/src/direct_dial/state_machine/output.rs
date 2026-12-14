use bevy::prelude::Message;

use crate::direct_dial;
use vocabulary;

#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub enum Output {
    Dial(vocabulary::Peer),
    SavePeerBook(direct_dial::PeerBook),
}

impl From<&direct_dial::state_machine::Output> for Option<vocabulary::NetCommand> {
    fn from(output: &direct_dial::state_machine::Output) -> Self {
        match output {
            direct_dial::state_machine::Output::Dial(peer) => {
                Some(vocabulary::NetCommand::Dial(peer.clone()))
            }
            direct_dial::state_machine::Output::SavePeerBook(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::direct_dial;
    use vocabulary;

    #[test]
    fn test_usage() {
        let dial = direct_dial::state_machine::Output::Dial(vocabulary::Peer {
            id: vocabulary::PeerId::from("alice"),
            addrs: vec![vocabulary::PeerAddr::from("/ip4/127.0.0.1/tcp/4001")],
        });
        assert!(matches!(
            Option::<vocabulary::NetCommand>::from(&dial),
            Some(vocabulary::NetCommand::Dial(peer)) if peer.id == vocabulary::PeerId::from("alice")
        ));
        let save =
            direct_dial::state_machine::Output::SavePeerBook(direct_dial::PeerBook::default());
        assert_eq!(Option::<vocabulary::NetCommand>::from(&save), None);
    }
}

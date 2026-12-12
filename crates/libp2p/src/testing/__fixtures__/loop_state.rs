use libp2p::identity::Keypair;

use crate::plugin;
use crate::swarm;
use leyline_protocols::p2p;
use vocabulary;

pub fn loop_state<Payload: vocabulary::GamePayload>() -> Result<
    (
        swarm::LoopState<Payload>,
        tokio::sync::mpsc::UnboundedReceiver<vocabulary::Incoming<Payload>>,
    ),
    String,
> {
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let config = swarm::RunnerConfig {
        mode: plugin::TransportMode::Both,
        mdns: plugin::MdnsMode::Disabled,
        game: vocabulary::GameId::from("test"),
        gossipsub: plugin::GossipsubConfig::default(),
        ready_debounce: std::time::Duration::from_millis(250),
    };
    let swarm = swarm::RunnerConfig::build_swarm::<Payload>(&config, Keypair::generate_ed25519())?;
    let state = swarm::LoopState::new(
        swarm,
        tx,
        p2p::ZoneSubscriptions::new(config.game.clone()),
        swarm::swarm_loop::PendingSnapshotReplies::default(),
        config.ready_debounce,
        config.mode,
    );
    Ok((state, rx))
}

#[cfg(test)]
mod tests {
    use vocabulary;

    use super::loop_state;
    use crate::plugin;

    #[test]
    fn test_usage() {
        let (state, _rx) = loop_state::<u32>().expect("swarm loop state");
        assert_eq!(state.subscriptions.game, vocabulary::GameId::from("test"));
        assert_eq!(state.mode, plugin::TransportMode::Both);
    }
}

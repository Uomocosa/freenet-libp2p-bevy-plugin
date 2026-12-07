use std::marker::PhantomData;

use crate::swarm;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;

#[must_use]
pub const fn task_override<Payload: p2p::traits::Message>(
    orchestrator_port: u16,
    peer: identity::Peer,
) -> swarm::TaskOverride<Payload> {
    swarm::TaskOverride {
        orchestrator_port,
        peer,
        marker: PhantomData,
    }
}

#[cfg(test)]
mod tests {
    use freenet_libp2p_bevy_core::testing as core_testing;

    use super::task_override;

    #[test]
    fn test_usage() {
        let task = task_override::<u8>(1, core_testing::peer("peer", &[]));
        assert_eq!(task.orchestrator_port, 1);
        assert_eq!(task.peer.id.as_str(), "peer");
    }
}

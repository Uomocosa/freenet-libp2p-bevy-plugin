use std::time::Duration;

use lele_bevy_state_machine::Now;

use crate::p2p;
use crate::testing;

pub fn step<Payload: p2p::traits::Message>(net: &mut testing::sim::Net<Payload>) {
    net.clock = net
        .clock
        .saturating_add(Duration::from_millis(net.step_millis));
    let mut routed_events = Vec::new();
    for (peer_id, peer) in &mut net.peers {
        for command in peer.endpoint.link.take_outbox() {
            let mut command_errors = Vec::new();
            let frame = p2p::SwarmTaskOverride::<Payload>::command_frame_for(
                &mut peer.endpoint.zones,
                &mut command_errors,
                command,
            );
            peer.endpoint.link.push_inbox(command_errors);
            let Some(frame) = frame else {
                continue;
            };
            routed_events.extend(
                testing::orchestrator_shared::OrchestratorShared::route_frame(
                    &mut net.router.router,
                    peer_id,
                    frame,
                ),
            );
        }
    }
    for (offset, routed) in net.router.schedule_routed_events(routed_events) {
        let at_step = net.step.saturating_add(offset);
        if let Some(recipient) = net.peers.get_mut(&routed.to) {
            recipient.receive(at_step, routed.event);
        }
    }
    let now_step = net.step;
    let now = Now(net.clock);
    for peer in net.peers.values_mut() {
        peer.app.insert_resource(now);
        peer.flush_and_update(now_step);
    }
    net.step = net.step.saturating_add(1);
}

#[cfg(test)]
mod tests {
    use super::step;
    use crate::identity;
    use crate::testing;

    #[test]
    fn test_usage() {
        let mut net =
            testing::sim::Net::<testing::DummyMessage>::new(identity::GameId::from("game"));
        let peer = testing::peer("a", &[]);
        net.add_peer(peer.clone(), testing::TestApp::new().into());
        step(&mut net);
        assert_eq!(net.step, 1);
        assert!(testing::ready_peer(net.app(&peer.id).expect("app")).is_some());
    }
}

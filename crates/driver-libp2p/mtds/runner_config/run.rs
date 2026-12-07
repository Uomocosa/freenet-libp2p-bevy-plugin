use std::time::Duration;

use futures::StreamExt;
use libp2p::identity::Keypair;

use crate::mtds;
use crate::plugin;
use crate::swarm;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;

pub async fn run<Payload: p2p::traits::Message>(
    config: &swarm::RunnerConfig,
    mut cmd_rx: tokio::sync::mpsc::UnboundedReceiver<p2p::Command<Payload>>,
    event_tx: tokio::sync::mpsc::UnboundedSender<p2p::Event<Payload>>,
    keypair: Keypair,
) {
    let mode = config.mode;
    let mut state = match mtds::runner_config::build_swarm::<Payload>(config, keypair) {
        Ok(swarm) => swarm::LoopState::new(
            swarm,
            event_tx,
            p2p::ZoneSubscriptions::new(config.game.clone()),
            swarm::swarm_loop::PendingSnapshotReplies::default(),
            mode,
        ),
        Err(e) => {
            event_tx.send(p2p::Event::Error(e)).ok();
            return;
        }
    };

    match mode {
        plugin::TransportMode::Tcp => {
            if let Ok(tcp_addr) = "/ip4/0.0.0.0/tcp/0".parse() {
                let _ = state.swarm.listen_on(tcp_addr);
            }
        }
        plugin::TransportMode::Quic => {
            if let Ok(quic_addr) = "/ip4/0.0.0.0/udp/0/quic-v1".parse() {
                let _ = state.swarm.listen_on(quic_addr);
            }
        }
        plugin::TransportMode::Both => {
            if let Ok(quic_addr) = "/ip4/0.0.0.0/udp/0/quic-v1".parse() {
                let _ = state.swarm.listen_on(quic_addr);
            }
            if let Ok(tcp_addr) = "/ip4/0.0.0.0/tcp/0".parse() {
                let _ = state.swarm.listen_on(tcp_addr);
            }
        }
        #[cfg(feature = "testing")]
        plugin::TransportMode::Memory => {
            if let Ok(memory_addr) = "/memory/0".parse() {
                let _ = state.swarm.listen_on(memory_addr);
            }
        }
    }

    let own_peer_id = identity::PeerId(state.swarm.local_peer_id().to_string());
    let mut mesh_deadline = tokio::time::Instant::now().checked_add(Duration::from_secs(30));

    loop {
        let now = tokio::time::Instant::now();
        let far = now.checked_add(Duration::from_secs(3600)).unwrap_or(now);
        let ready_sleep = tokio::time::sleep_until(state.ready_deadline.unwrap_or(far));
        tokio::pin!(ready_sleep);
        let mesh_sleep = tokio::time::sleep_until(mesh_deadline.unwrap_or(far));
        tokio::pin!(mesh_sleep);
        tokio::select! {
            () = &mut ready_sleep, if state.ready_deadline.is_some() => {
                let addrs = std::mem::take(&mut state.listen_addrs);
                let me = identity::Peer { id: own_peer_id.clone(), addrs };
                state.event_tx.send(p2p::Event::Net(p2p::NetEvent::Ready(me))).ok();
                state.ready_deadline = None;
            }
            () = &mut mesh_sleep => {
                state.log_mesh_snapshot();
                mesh_deadline = tokio::time::Instant::now().checked_add(Duration::from_secs(30));
            }
            cmd = cmd_rx.recv() => {
                if !state.dispatch_command(&config.gossipsub, cmd) {
                    break;
                }
            }
            event = state.swarm.select_next_some() => {
                state.handle_swarm_event(event);
            }
        }
    }
}

// no test_usage necessary

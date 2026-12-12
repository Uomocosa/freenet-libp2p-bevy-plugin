use std::time::Duration;

use futures::StreamExt;
use libp2p::identity::Keypair;

use crate::mtds;
use crate::plugin;
use crate::swarm;
#[cfg(feature = "testing")]
use crate::testing;
use leyline_protocols::p2p;
use vocabulary;

#[rustfmt::skip]
pub async fn run<Payload: vocabulary::GamePayload>(
    config: &swarm::RunnerConfig,
    mut cmd_rx: tokio::sync::mpsc::UnboundedReceiver<vocabulary::Outgoing<Payload>>,
    event_tx: tokio::sync::mpsc::UnboundedSender<vocabulary::Incoming<Payload>>,
    keypair: Keypair,
    #[cfg(feature = "testing")] mut test_cmd_rx: Option<
        tokio::sync::mpsc::UnboundedReceiver<testing::TestCommand>,
    >,
) {
    let mode = config.mode;
    let ready_debounce = config.ready_debounce;
    let mut state = match mtds::runner_config::build_swarm::<Payload>(config, keypair) {
        Ok(swarm) => swarm::LoopState::new(
            swarm,
            event_tx,
            p2p::ZoneSubscriptions::new(config.game.clone()),
            swarm::swarm_loop::PendingSnapshotReplies::default(),
            ready_debounce,
            mode,
        ),
        Err(e) => {
            event_tx.send(vocabulary::Incoming::Error(e)).ok();
            return;
        }
    };
    match mode {
        plugin::TransportMode::Tcp => { if let Ok(addr) = "/ip4/0.0.0.0/tcp/0".parse() { let _ = state.swarm.listen_on(addr); } }
        plugin::TransportMode::Quic => { if let Ok(addr) = "/ip4/0.0.0.0/udp/0/quic-v1".parse() { let _ = state.swarm.listen_on(addr); } }
        plugin::TransportMode::Both => {
            if let Ok(addr) = "/ip4/0.0.0.0/udp/0/quic-v1".parse() { let _ = state.swarm.listen_on(addr); }
            if let Ok(addr) = "/ip4/0.0.0.0/tcp/0".parse() { let _ = state.swarm.listen_on(addr); }
        }
        #[cfg(feature = "testing")]
        plugin::TransportMode::Memory => { if let Ok(addr) = "/memory/0".parse() { let _ = state.swarm.listen_on(addr); } }
    }
    let own_peer_id = vocabulary::PeerId(state.swarm.local_peer_id().to_string());
    let mut mesh_deadline = tokio::time::Instant::now().checked_add(Duration::from_secs(30));
    loop {
        let now = tokio::time::Instant::now();
        let far = now.checked_add(Duration::from_secs(3600)).unwrap_or(now);
        let ready_sleep = tokio::time::sleep_until(state.ready_deadline.unwrap_or(far));
        let mesh_sleep = tokio::time::sleep_until(mesh_deadline.unwrap_or(far));
        tokio::pin!(ready_sleep);
        tokio::pin!(mesh_sleep);
        tokio::select! {
            () = &mut ready_sleep, if state.ready_deadline.is_some() => {
                let addrs = std::mem::take(&mut state.listen_addrs);
                let me = vocabulary::Peer { id: own_peer_id.clone(), addrs };
                state.event_tx.send(vocabulary::Incoming::Net(vocabulary::NetEvent::Ready(me))).ok();
                state.ready_deadline = None;
            }
            () = &mut mesh_sleep => {
                state.log_mesh_snapshot();
                mesh_deadline = tokio::time::Instant::now().checked_add(Duration::from_secs(30));
            }
            cmd = cmd_rx.recv() => {
                if !state.dispatch_command(&config.gossipsub, cmd) { break; }
            }
            test_cmd = async {
                #[cfg(feature = "testing")]
                { match &mut test_cmd_rx { Some(rx) => rx.recv().await, None => std::future::pending::<Option<testing::TestCommand>>().await } }
                #[cfg(not(feature = "testing"))]
                { std::future::pending::<Option<()>>().await }
            }, if {
                #[cfg(feature = "testing")]
                { test_cmd_rx.is_some() }
                #[cfg(not(feature = "testing"))]
                { false }
            } => {
                #[cfg(feature = "testing")]
                match test_cmd {
                    Some(command) => state.dispatch_test_command(command),
                    None => { test_cmd_rx = None; }
                }
                #[cfg(not(feature = "testing"))]
                let _ = test_cmd;
            }
            event = state.swarm.select_next_some() => { state.handle_swarm_event(event); }
        }
    }
}

// no test_usage necessary

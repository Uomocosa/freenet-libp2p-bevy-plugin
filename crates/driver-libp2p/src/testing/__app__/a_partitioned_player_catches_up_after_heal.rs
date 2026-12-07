use std::time::Duration;

use bevy::ecs::message::MessageCursor;
use bevy::prelude::Messages;

use crate::plugin;
use crate::testing;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;
use freenet_libp2p_bevy_core::replica_sync;
use freenet_libp2p_bevy_core::testing as core_testing;
use freenet_libp2p_bevy_core::time;

const READY_ROUNDS: usize = 400;
const CONNECT_ROUNDS: usize = 400;
const SYNC_ROUNDS: usize = 400;
const PARTITION_ROUNDS: usize = 100;
const RECOVER_ROUNDS: usize = 2000;
const SETTLE: Duration = Duration::from_millis(25);

#[rustfmt::skip]
#[must_use = "returns the scenario result"]
pub fn a_partitioned_player_catches_up_after_heal(
    mode: plugin::TransportMode,
) -> Result<(), String> {
    let game = identity::GameId::from("game-sync");
    let zone = identity::ZoneName::from("zone-sync");
    let mut app_a = testing::player_node(&game, mode);
    let mut app_b = testing::player_node(&game, mode);
    let (mut a_ready, mut b_ready) = (None, None);
    for _ in 0..READY_ROUNDS {
        app_a.update(); app_b.update();
        if a_ready.is_none() { a_ready = core_testing::ready_peer(&app_a); }
        if b_ready.is_none() { b_ready = core_testing::ready_peer(&app_b); }
        if a_ready.is_some() && b_ready.is_some() { break; }
        std::thread::sleep(SETTLE);
    }
    let a_peer = core_testing::dialable(&a_ready.ok_or("a not ready")?);
    let b_peer = core_testing::dialable(&b_ready.ok_or("b not ready")?);
    app_a.world_mut().resource_mut::<p2p::Link<core_testing::DummyMessage>>().send(p2p::Command::Net(p2p::NetCommand::AddReachablePeer(b_peer.clone())));
    app_a.world_mut().resource_mut::<p2p::Link<core_testing::DummyMessage>>().send(p2p::Command::Net(p2p::NetCommand::Dial(b_peer.clone())));
    app_b.world_mut().resource_mut::<p2p::Link<core_testing::DummyMessage>>().send(p2p::Command::Net(p2p::NetCommand::AddReachablePeer(a_peer.clone())));
    let (mut a_events, mut b_events): (MessageCursor<p2p::NetEvent>, MessageCursor<p2p::NetEvent>) = (
        app_a.world().resource::<Messages<p2p::NetEvent>>().get_cursor(),
        app_b.world().resource::<Messages<p2p::NetEvent>>().get_cursor(),
    );
    let (mut a_connected, mut b_connected) = (false, false);
    for _ in 0..CONNECT_ROUNDS {
        app_a.update(); app_b.update();
        for event in a_events.read(app_a.world().resource::<Messages<p2p::NetEvent>>()) { if let p2p::NetEvent::PeerConnected(peer) = event && *peer == b_peer.id { a_connected = true; } }
        for event in b_events.read(app_b.world().resource::<Messages<p2p::NetEvent>>()) { if let p2p::NetEvent::PeerConnected(peer) = event && *peer == a_peer.id { b_connected = true; } }
        if a_connected && b_connected { break; }
        std::thread::sleep(SETTLE);
    }
    if !(a_connected && b_connected) { return Err("peers did not connect".to_owned()); }
    let prefix = p2p::HistoryKeyPrefix::new(&game, &zone, time::UnixTime::now());
    core_testing::join_player(&mut app_a, &zone, &prefix);
    core_testing::join_player(&mut app_b, &zone, &prefix);
    let mut synced = false;
    for _ in 0..SYNC_ROUNDS {
        app_a.update(); app_b.update();
        let both_ready = [&app_a, &app_b].iter().all(|app| app.world().get_resource::<replica_sync::bevy_systems::SyncState<core_testing::KeyValueOp>>().is_some_and(|state| state.phase == replica_sync::state_machine::Phase::Ready));
        if both_ready { synced = true; break; }
        std::thread::sleep(SETTLE);
    }
    if !synced { return Err("players did not sync".to_owned()); }
    app_a.world_mut().resource_mut::<replica_sync::PendingOps<core_testing::KeyValueMap>>().ops.push(core_testing::KeyValueOp { key: 1, value: 10 });
    let mut converged = false;
    for _ in 0..SYNC_ROUNDS {
        app_a.update(); app_b.update();
        let a_has = app_a.world().get_resource::<core_testing::KeyValueMap>().is_some_and(|map| map.entries.get(&1) == Some(&10));
        let b_has = app_b.world().get_resource::<core_testing::KeyValueMap>().is_some_and(|map| map.entries.get(&1) == Some(&10));
        if a_has && b_has { converged = true; break; }
        std::thread::sleep(SETTLE);
    }
    if !converged { return Err("B did not receive initial op".to_owned()); }
    let control_a = app_a.world().resource::<testing::TestControl>().clone();
    let control_b = app_b.world().resource::<testing::TestControl>().clone();
    control_a.block_peer(&b_peer.id); control_b.block_peer(&a_peer.id);
    app_a.world_mut().resource_mut::<replica_sync::PendingOps<core_testing::KeyValueMap>>().ops.push(core_testing::KeyValueOp { key: 2, value: 20 });
    let mut leaked = false;
    for _ in 0..PARTITION_ROUNDS {
        app_a.update(); app_b.update();
        if app_b.world().get_resource::<core_testing::KeyValueMap>().is_some_and(|map| map.entries.get(&2) == Some(&20)) { leaked = true; break; }
        std::thread::sleep(SETTLE);
    }
    if leaked { return Err("B received key 2 while partitioned".to_owned()); }
    control_a.unblock_peer(&b_peer.id); control_b.unblock_peer(&a_peer.id);
    for _ in 0..20 { app_a.update(); app_b.update(); std::thread::sleep(SETTLE); }
    let mut recovered = false;
    for round in 0..RECOVER_ROUNDS {
        if round.rem_euclid(40) == 0 {
            app_a.world_mut().resource_mut::<p2p::Link<core_testing::DummyMessage>>().send(p2p::Command::Net(p2p::NetCommand::Dial(b_peer.clone())));
            app_b.world_mut().resource_mut::<p2p::Link<core_testing::DummyMessage>>().send(p2p::Command::Net(p2p::NetCommand::Dial(a_peer.clone())));
        }
        app_a.update(); app_b.update();
        if app_b.world().get_resource::<core_testing::KeyValueMap>().is_some_and(|map| map.entries.get(&2) == Some(&20)) { recovered = true; break; }
        std::thread::sleep(SETTLE);
    }
    if !recovered { return Err("B did not catch up after heal".to_owned()); }
    let a_map = app_a.world().get_resource::<core_testing::KeyValueMap>().cloned().ok_or("missing a map")?;
    let b_map = app_b.world().get_resource::<core_testing::KeyValueMap>().cloned().ok_or("missing b map")?;
    if a_map != b_map { return Err("maps diverged after heal".to_owned()); }
    Ok(())
}

// no test_usage necessary

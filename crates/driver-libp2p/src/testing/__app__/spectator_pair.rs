use std::time::Duration;

use bevy::ecs::message::MessageCursor;
use bevy::prelude::Messages;

use crate::plugin;
use crate::testing;
use freenet_libp2p_bevy_core::identity;
use freenet_libp2p_bevy_core::p2p;
use freenet_libp2p_bevy_core::peers;
use freenet_libp2p_bevy_core::testing as core_testing;
use freenet_libp2p_bevy_core::time;

const READY_ROUNDS: usize = 400;
const CONNECT_ROUNDS: usize = 400;
const SETTLE: Duration = Duration::from_millis(25);

#[must_use]
pub fn spectator_pair(
    mode: plugin::TransportMode,
) -> Option<(
    core_testing::TestApp,
    core_testing::TestApp,
    identity::ZoneName,
    p2p::HistoryKeyPrefix,
)> {
    let game = identity::GameId::from("game-spectator");
    let zone = identity::ZoneName::from("zone-spectator");
    let mut player = testing::spectator_node(&game, Some(core_testing::history_config()), mode);
    let mut spectator = testing::spectator_node(&game, None, mode);
    let (mut player_ready, mut spectator_ready) = (None, None);
    for _ in 0..READY_ROUNDS {
        player.update();
        spectator.update();
        if player_ready.is_none() {
            player_ready = core_testing::ready_peer(&player);
        }
        if spectator_ready.is_none() {
            spectator_ready = core_testing::ready_peer(&spectator);
        }
        if player_ready.is_some() && spectator_ready.is_some() {
            break;
        }
        std::thread::sleep(SETTLE);
    }
    let player_peer = core_testing::dialable(&player_ready?);
    let spectator_ready_peer = spectator_ready?;
    let spectator_peer = core_testing::dialable(&spectator_ready_peer);
    spectator
        .world_mut()
        .spawn((peers::Peer::from(spectator_ready_peer.id), peers::Me));
    spectator
        .world_mut()
        .resource_mut::<p2p::Link<core_testing::DummyMessage>>()
        .send(p2p::Command::Net(p2p::NetCommand::AddReachablePeer(
            player_peer.clone(),
        )));
    spectator
        .world_mut()
        .resource_mut::<p2p::Link<core_testing::DummyMessage>>()
        .send(p2p::Command::Net(p2p::NetCommand::Dial(
            player_peer.clone(),
        )));
    player
        .world_mut()
        .resource_mut::<p2p::Link<core_testing::DummyMessage>>()
        .send(p2p::Command::Net(p2p::NetCommand::AddReachablePeer(
            spectator_peer.clone(),
        )));
    let mut player_events: MessageCursor<p2p::NetEvent> = player
        .world()
        .resource::<Messages<p2p::NetEvent>>()
        .get_cursor();
    let mut spectator_events: MessageCursor<p2p::NetEvent> = spectator
        .world()
        .resource::<Messages<p2p::NetEvent>>()
        .get_cursor();
    let (mut player_connected, mut spectator_connected) = (false, false);
    for _ in 0..CONNECT_ROUNDS {
        player.update();
        spectator.update();
        for event in player_events.read(player.world().resource::<Messages<p2p::NetEvent>>()) {
            if let p2p::NetEvent::PeerConnected(peer) = event
                && *peer == spectator_peer.id
            {
                player_connected = true;
            }
        }
        for event in spectator_events.read(spectator.world().resource::<Messages<p2p::NetEvent>>())
        {
            if let p2p::NetEvent::PeerConnected(peer) = event
                && *peer == player_peer.id
            {
                spectator_connected = true;
            }
        }
        if player_connected && spectator_connected {
            break;
        }
        std::thread::sleep(SETTLE);
    }
    if !(player_connected && spectator_connected) {
        return None;
    }
    let prefix = p2p::HistoryKeyPrefix::new(&game, &zone, time::UnixTime::now());
    core_testing::join_player(&mut player, &zone, &prefix);
    player
        .world_mut()
        .resource_mut::<core_testing::KeyValueMap>()
        .entries
        .insert(1, 10);
    Some((player, spectator, zone, prefix))
}

// no test_usage necessary

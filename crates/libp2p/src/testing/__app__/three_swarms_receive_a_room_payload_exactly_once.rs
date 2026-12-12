use std::time::Duration;

use crate::plugin;
use crate::testing;
use leyline_protocols::p2p;
use leyline_protocols::testing as protocols_testing;
use vocabulary;

const SUBSCRIPTION_SETTLE: Duration = Duration::from_millis(100);
const READY_TIMEOUT: Duration = Duration::from_secs(10);
const ROOM_MESSAGE_TIMEOUT: Duration = Duration::from_secs(5);

pub async fn three_swarms_receive_a_room_payload_exactly_once(
    mode: plugin::TransportMode,
) -> Result<(), String> {
    let game = vocabulary::GameId::from("game");
    let room = vocabulary::ZoneName::from("room-a");
    let mut hub = testing::network_node_with::<protocols_testing::DummyMessage>(&game, mode);
    let mut left = testing::network_node_with::<protocols_testing::DummyMessage>(&game, mode);
    let mut right = testing::network_node_with::<protocols_testing::DummyMessage>(&game, mode);
    let is_room_message = |event: &vocabulary::Incoming<protocols_testing::DummyMessage>| matches!(event, vocabulary::Incoming::ZoneMessage { zone: seen, .. } if seen == &room);
    for node in [&mut hub, &mut left, &mut right] {
        node.commands
            .send(vocabulary::Outgoing::Net(p2p::NetCommand::SubscribeZone {
                zone: room.clone(),
            }))
            .map_err(|_| "subscribe command failed".to_owned())?;
    }
    let hub_peer = testing::wait_ready_node(&mut hub, READY_TIMEOUT)
        .await
        .ok_or("hub did not become ready")?;
    let left_peer = testing::wait_ready_node(&mut left, READY_TIMEOUT)
        .await
        .ok_or("left did not become ready")?;
    let right_peer = testing::wait_ready_node(&mut right, READY_TIMEOUT)
        .await
        .ok_or("right did not become ready")?;
    left.commands
        .send(vocabulary::Outgoing::Net(p2p::NetCommand::Dial(
            protocols_testing::dialable(&hub_peer),
        )))
        .map_err(|_| "left dial command failed".to_owned())?;
    right
        .commands
        .send(vocabulary::Outgoing::Net(p2p::NetCommand::Dial(
            protocols_testing::dialable(&hub_peer),
        )))
        .map_err(|_| "right dial command failed".to_owned())?;
    if !protocols_testing::wait_connected_to_all(
        &mut hub,
        &[left_peer.id.clone(), right_peer.id.clone()],
    )
    .await
    {
        return Err("hub did not connect to both peers".to_owned());
    }
    if !protocols_testing::wait_connected_to_all(&mut left, std::slice::from_ref(&hub_peer.id))
        .await
    {
        return Err("left did not connect to hub".to_owned());
    }
    if !protocols_testing::wait_connected_to_all(&mut right, std::slice::from_ref(&hub_peer.id))
        .await
    {
        return Err("right did not connect to hub".to_owned());
    }
    tokio::time::sleep(SUBSCRIPTION_SETTLE).await;
    hub.commands
        .send(vocabulary::Outgoing::PublishInJoinedZone {
            payload: protocols_testing::DummyMessage(42),
        })
        .map_err(|_| "publish command failed".to_owned())?;
    for node in [&mut left, &mut right] {
        let Some(event) = protocols_testing::wait_for_message(
            &mut node.events,
            ROOM_MESSAGE_TIMEOUT,
            &is_room_message,
        )
        .await
        else {
            return Err("room message did not arrive".to_owned());
        };
        let vocabulary::Incoming::ZoneMessage {
            zone: seen,
            from,
            payload,
        } = event
        else {
            return Err("expected a room message".to_owned());
        };
        if seen != room || from != hub_peer.id || payload != protocols_testing::DummyMessage(42) {
            return Err("unexpected room message".to_owned());
        }
        if protocols_testing::wait_for_message(
            &mut node.events,
            SUBSCRIPTION_SETTLE,
            &is_room_message,
        )
        .await
        .is_some()
        {
            return Err("duplicate room message".to_owned());
        }
    }
    hub.handle.abort();
    left.handle.abort();
    right.handle.abort();
    Ok(())
}

// no test_usage necessary

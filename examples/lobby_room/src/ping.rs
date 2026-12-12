use bevy::prelude::*;
use derive_more::Deref;
use discovery::state_machine::DiscoveryState;
use lobby_room_plugin::discovery;
use lobby_room_plugin::{p2p, vocabulary};
use serde::{Deserialize, Serialize};

use crate::local_user;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Deref)]
pub struct PingPayload(pub vocabulary::Username);

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Deref)]
pub struct IsRoomPingEnabled(pub bool);

/// The peers this one has received a room message from, for `wait-room-messages`.
#[derive(Resource, Debug, Default, Clone, PartialEq, Eq)]
pub struct RoomMessageSenders {
    pub peers: std::collections::BTreeSet<vocabulary::PeerId>,
}

pub fn publish_room_ping(
    time: Res<Time>,
    is_enabled: Res<IsRoomPingEnabled>,
    user: Res<local_user::LocalUser>,
    state: Option<Res<DiscoveryState>>,
    mut commands: ResMut<p2p::PendingCommands<PingPayload>>,
    mut accumulator: Local<f32>,
) {
    let time = time.into_inner();
    let is_enabled = is_enabled.into_inner();
    let user = user.into_inner();
    let Some(state) = state.map(Res::into_inner) else {
        return;
    };
    if !**is_enabled {
        return;
    }
    *accumulator += time.delta_secs();
    if *accumulator < 1.0 {
        return;
    }
    *accumulator = 0.0;
    let is_connected_in_room = state.connected_members().next().is_some();
    if is_connected_in_room {
        commands.push(vocabulary::Outgoing::PublishInJoinedZone {
            payload: PingPayload(user.0.clone()),
        });
    }
}

pub fn log_room_messages(
    mut events: ResMut<p2p::PendingEvents<PingPayload>>,
    mut senders: ResMut<RoomMessageSenders>,
) {
    for event in events.take_all() {
        if let vocabulary::Incoming::ZoneMessage {
            zone: room,
            from,
            payload,
        } = event
        {
            tracing::info!(
                target: "discovery",
                room = %room.as_str(),
                from = %from.as_str(),
                user = %payload.as_str(),
                "lobby room_message"
            );
            senders.peers.insert(from);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::prelude::*;

    use lobby_room_plugin::discovery;
    use lobby_room_plugin::time;
    use lobby_room_plugin::{p2p, vocabulary};

    use super::{IsRoomPingEnabled, PingPayload, log_room_messages, publish_room_ping};
    use crate::local_user::LocalUser;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        app.init_resource::<Time>();
        app.insert_resource(IsRoomPingEnabled(true));
        app.insert_resource(LocalUser(vocabulary::Username::from("alice")));
        let mut members = discovery::Members::new();
        members.insert(
            vocabulary::PeerId::from("peer-b"),
            discovery::RoomMember {
                peer: vocabulary::Peer {
                    id: vocabulary::PeerId::from("peer-b"),
                    addrs: Vec::new(),
                },
                updated_at: time::UnixTime::EPOCH,
                display_name: Some(vocabulary::Username::from("bob")),
                membership: discovery::RoomMembership::Occupant,
            },
        );
        let state =
            lobby_room_plugin::testing::DiscoveryStateBuilder::new(vocabulary::PeerId::from("me"))
                .in_room(discovery::JoinedRoom {
                    name: discovery::RoomName::from("alpha"),
                    created_at: time::UnixTime::EPOCH,
                    phase: discovery::JoinPhase::Ready,
                    members,
                    how_entered: discovery::HowRoomWasEntered::Created,
                })
                .with_connected(vec![vocabulary::PeerId::from("peer-b")])
                .build();
        app.insert_resource(state);
        app.insert_resource(p2p::PendingCommands::<PingPayload>::default());
        app.insert_resource(p2p::PendingEvents(vec![
            vocabulary::Incoming::ZoneMessage {
                zone: vocabulary::ZoneName::from("alpha"),
                from: vocabulary::PeerId::from("peer-b"),
                payload: PingPayload(vocabulary::Username::from("bob")),
            },
        ]));
        app.init_resource::<super::RoomMessageSenders>();
        app.add_systems(Update, (publish_room_ping, log_room_messages));
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs(1));
        app.update();
        let commands = app.world().resource::<p2p::PendingCommands<PingPayload>>();
        assert_eq!(commands.len(), 1);
        let events = app.world().resource::<p2p::PendingEvents<PingPayload>>();
        assert!(events.is_empty());
        assert_eq!(
            app.world()
                .resource::<super::RoomMessageSenders>()
                .peers
                .len(),
            1
        );
    }
}

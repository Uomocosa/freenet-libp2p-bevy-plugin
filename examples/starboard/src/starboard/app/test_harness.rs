use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::prelude::*;
use discovery::state_machine::DiscoveryState;
use freenet_libp2p_bevy_plugin::lobby_room::discovery;
use freenet_libp2p_bevy_plugin::time;
use freenet_libp2p_bevy_plugin::{p2p, replica_sync, vocabulary};

use crate::starboard;

pub fn add_starboard_plugins(
    app: &mut App,
    game: &vocabulary::GameId,
    history: Option<replica_sync::HistoryConfig>,
    room: &discovery::RoomName,
) {
    app.add_plugins(discovery::Plugin::new(discovery::Config::default()));
    app.add_plugins(
        replica_sync::SyncPlugin::<starboard::canvas::Canvas>::new(game.clone())
            .with_history_config(history),
    );
    let placeholder = vocabulary::PeerId::from("placeholder");
    app.insert_resource(room_status(&placeholder, room, Vec::new()));
    app.init_resource::<ButtonInput<MouseButton>>();
    app.init_resource::<AccumulatedMouseScroll>();
    app.add_message::<discovery::Event>();
    app.add_plugins(starboard::app::StarboardTestPlugin::default());
}

pub fn room_status(
    me: &vocabulary::PeerId,
    room: &discovery::RoomName,
    members: Vec<vocabulary::PeerId>,
) -> DiscoveryState {
    let connected = members.clone();
    let mut room_members = discovery::Members::new();
    for peer in members {
        room_members.insert(
            peer.clone(),
            discovery::RoomMember {
                peer: vocabulary::Peer {
                    id: peer,
                    addrs: Vec::new(),
                },
                updated_at: time::UnixTime::EPOCH,
                display_name: None,
                membership: discovery::RoomMembership::Occupant,
            },
        );
    }
    freenet_libp2p_bevy_plugin::lobby_room::testing::DiscoveryStateBuilder::new(me.clone())
        .with_connected(connected)
        .in_room(discovery::JoinedRoom {
            name: room.clone(),
            created_at: time::UnixTime::from_secs(1),
            phase: discovery::JoinPhase::Ready,
            members: room_members,
            how_entered: discovery::HowRoomWasEntered::Created,
        })
        .build()
}

pub fn join(app: &mut App, room: &discovery::RoomName, members: Vec<vocabulary::PeerId>) {
    let me = ready(app).map_or_else(|| vocabulary::PeerId::from("me"), |peer| peer.id);
    app.insert_resource(room_status(&me, room, members));
    app.world_mut()
        .resource_mut::<Messages<discovery::Event>>()
        .write(discovery::Event::Joined(room.clone()));
}

pub fn ready(app: &App) -> Option<vocabulary::Peer> {
    (**app.world().resource::<p2p::LocalPeer>()).clone()
}

// no test_usage necessary

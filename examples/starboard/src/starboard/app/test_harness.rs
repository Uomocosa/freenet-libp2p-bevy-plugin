use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::prelude::*;
use discovery::state_machine::DiscoveryState;
use freenet_libp2p_bevy_plugin::lobby_room::discovery;
use freenet_libp2p_bevy_plugin::time;
use freenet_libp2p_bevy_plugin::{identity, p2p, replica_sync};

use crate::starboard;

pub fn sim_net(
    game: &identity::GameId,
) -> freenet_libp2p_bevy_plugin::testing::sim::Net<starboard::room::CursorUpdate> {
    freenet_libp2p_bevy_plugin::testing::sim::Net::new(game.clone())
}

pub fn add_sim_node(
    net: &mut freenet_libp2p_bevy_plugin::testing::sim::Net<starboard::room::CursorUpdate>,
    game: &identity::GameId,
    username: &str,
    room: &discovery::RoomName,
) -> identity::Peer {
    let peer = freenet_libp2p_bevy_plugin::testing::peer(username, &[]);
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        ImagePlugin::default_nearest(),
    ));
    net.add_peer_with(peer.clone(), app, |app| {
        add_starboard_plugins(app, game, None, &peer.id, room);
    });
    peer
}

pub fn sim_dial(
    net: &mut freenet_libp2p_bevy_plugin::testing::sim::Net<starboard::room::CursorUpdate>,
    from: &identity::Peer,
    to: &identity::Peer,
) {
    {
        let mut link = net
            .app_mut(&from.id)
            .expect("dialer")
            .world_mut()
            .resource_mut::<p2p::Link<starboard::room::CursorUpdate>>();
        link.send(p2p::Command::Net(p2p::NetCommand::AddReachablePeer(
            to.clone(),
        )));
        link.send(p2p::Command::Net(p2p::NetCommand::Dial(to.clone())));
    }
    net.app_mut(&to.id)
        .expect("target")
        .world_mut()
        .resource_mut::<p2p::Link<starboard::room::CursorUpdate>>()
        .send(p2p::Command::Net(p2p::NetCommand::AddReachablePeer(
            from.clone(),
        )));
    assert!(
        net.run_until(10, |net| net.is_connected(&from.id, &to.id)),
        "the peers never connected"
    );
}

fn add_starboard_plugins(
    app: &mut App,
    game: &identity::GameId,
    history: Option<replica_sync::HistoryConfig>,
    me: &identity::PeerId,
    room: &discovery::RoomName,
) {
    app.add_plugins(discovery::Plugin::new(discovery::Config::default()));
    app.add_plugins(
        replica_sync::SyncPlugin::<starboard::canvas::Canvas>::new(game.clone())
            .with_history_config(history),
    );
    app.insert_resource(room_status(me, room, Vec::new()));
    app.init_resource::<ButtonInput<MouseButton>>();
    app.init_resource::<AccumulatedMouseScroll>();
    app.add_message::<discovery::Event>();
    app.add_plugins(starboard::app::StarboardTestPlugin::default());
}

pub fn room_status(
    me: &identity::PeerId,
    room: &discovery::RoomName,
    members: Vec<identity::PeerId>,
) -> DiscoveryState {
    let connected = members.clone();
    let mut room_members = discovery::Members::new();
    for peer in members {
        room_members.insert(
            peer.clone(),
            discovery::RoomMember {
                peer: identity::Peer {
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

pub fn join(app: &mut App, room: &discovery::RoomName, members: Vec<identity::PeerId>) {
    let me = ready(app).map_or_else(|| identity::PeerId::from("me"), |peer| peer.id);
    app.insert_resource(room_status(&me, room, members));
    app.world_mut()
        .resource_mut::<Messages<discovery::Event>>()
        .write(discovery::Event::Joined(room.clone()));
}

pub fn ready(app: &App) -> Option<identity::Peer> {
    (**app.world().resource::<p2p::LocalPeer>()).clone()
}

// no test_usage necessary

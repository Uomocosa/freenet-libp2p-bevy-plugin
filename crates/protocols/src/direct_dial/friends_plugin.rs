use bevy::prelude::App;
use derive_more::Deref;

use crate::direct_dial;
use crate::p2p;
use crate::peers;
use crate::presence;
use bevy::prelude::*;
use lele_bevy_state_machine::{Now, StateMachinePlugin, StateMachineSystems};
use vocabulary;

#[derive(Deref)]
pub struct FriendsPlugin(pub direct_dial::Config);

impl FriendsPlugin {
    #[must_use]
    pub const fn new(config: direct_dial::Config) -> Self {
        Self(config)
    }
}

impl bevy::prelude::Plugin for FriendsPlugin {
    fn build(&self, app: &mut App) {
        let config: direct_dial::Config = (**self).clone();
        let mut startup_error: Option<String> = None;
        let book = config
            .as_ref()
            .map_or_else(direct_dial::PeerBook::default, |path| {
                match direct_dial::PeerBook::try_from(path.as_path()) {
                    Ok(book) => book,
                    Err(direct_dial::PeerBookError::Codec(_)) => {
                        if let Some(quarantined) =
                            direct_dial::PeerBook::quarantine_corrupt_file(path)
                        {
                            tracing::error!(
                                target: "direct_dial",
                                path = %quarantined.display(),
                                "direct_dial friends list corrupt; moved aside"
                            );
                            startup_error = Some(format!(
                                "friends list was corrupt; saved a copy at {}",
                                quarantined.display()
                            ));
                        } else {
                            tracing::error!(
                                target: "direct_dial",
                                path = %path.display(),
                                "direct_dial friends list corrupt and could not be moved aside"
                            );
                            startup_error = Some(String::from(
                                "friends list is corrupt and could not be moved aside",
                            ));
                        }
                        direct_dial::PeerBook::default()
                    }
                    Err(error) => {
                        tracing::error!(
                            target: "direct_dial",
                            path = %path.display(),
                            error = %error,
                            "direct_dial friends list unreadable"
                        );
                        direct_dial::PeerBook::default()
                    }
                }
            });
        app.insert_resource(config);
        app.insert_resource(direct_dial::FriendAddressError(startup_error));
        let now = app
            .world()
            .get_resource::<Now<vocabulary::UnixTime>>()
            .map_or_else(vocabulary::UnixTime::now, |now| **now);
        app.insert_resource(direct_dial::state_machine::DialState::from_peer_book(
            &book, now,
        ));
        app.add_message::<vocabulary::NetCommand>();
        app.add_message::<vocabulary::NetEvent>();
        app.init_resource::<vocabulary::LocalPeer>();
        app.init_resource::<p2p::ObservedAddr>();
        app.add_plugins(
            StateMachinePlugin::<direct_dial::state_machine::DialState>::default()
                .periodic()
                .output_into::<vocabulary::NetCommand>(),
        );
        app.add_systems(
            Update,
            direct_dial::bevy_systems::translate_net_events_to_dial_inputs.in_set(
                StateMachineSystems::collect_inputs::<direct_dial::state_machine::DialState>(),
            ),
        );
        app.add_systems(
            Update,
            direct_dial::bevy_systems::save_peer_book.in_set(
                StateMachineSystems::perform_outputs::<direct_dial::state_machine::DialState>(),
            ),
        );
        app.add_systems(
            Update,
            direct_dial::bevy_systems::project_friends_to_entities
                .after(peers::bevy_systems::track_peer_connections)
                .before(peers::bevy_systems::despawn_orphan_peers),
        );
        app.add_message::<direct_dial::FriendAddressSubmitted>();
        app.init_resource::<direct_dial::OwnShareAddress>();
        app.init_resource::<direct_dial::FriendsView>();
        app.init_resource::<presence::PeerPresence>();
        app.add_systems(Update, direct_dial::bevy_systems::update_own_share_address);
        app.add_systems(
            Update,
            direct_dial::bevy_systems::rebuild_friends_view
                .after(peers::bevy_systems::track_peer_connections)
                .after(presence::PresenceSet::Publish),
        );
        app.add_systems(
            Update,
            direct_dial::bevy_systems::validate_friend_submissions.in_set(
                StateMachineSystems::collect_inputs::<direct_dial::state_machine::DialState>(),
            ),
        );
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;
    use lele_bevy_state_machine::traits::StateMachine;

    use super::FriendsPlugin;
    use crate::direct_dial;
    use crate::p2p;
    use crate::testing;
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(FriendsPlugin::new(direct_dial::Config::from(None)));
        app.world_mut()
            .insert_resource(vocabulary::LocalPeer(Some(vocabulary::Peer {
                id: vocabulary::PeerId::from("me"),
                addrs: Vec::new(),
            })));
        app.world_mut()
            .insert_resource(p2p::ObservedAddr(Some(vocabulary::PeerAddr::from(
                "/ip4/1.2.3.4/tcp/4001",
            ))));
        app.world_mut()
            .write_message(vocabulary::NetEvent::ObservedAddr(
                vocabulary::PeerAddr::from("/ip4/1.2.3.4/tcp/4001"),
            ));
        app.update();
        assert!(
            app.world()
                .get_resource::<direct_dial::state_machine::DialState>()
                .is_some()
        );
        assert_eq!(
            app.world()
                .resource::<direct_dial::OwnShareAddress>()
                .as_ref()
                .and_then(|address| address.full.as_deref()),
            Some("/ip4/1.2.3.4/tcp/4001/p2p/me")
        );
    }

    #[test]
    fn a_bad_friend_address_shows_an_error() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(FriendsPlugin::new(direct_dial::Config::from(None)));
        app.world_mut()
            .resource_mut::<Messages<direct_dial::FriendAddressSubmitted>>()
            .write(direct_dial::FriendAddressSubmitted(String::from(
                "not a multiaddr",
            )));
        app.update();
        assert_eq!(
            app.world()
                .resource::<direct_dial::FriendAddressError>()
                .as_deref(),
            Some("bad address: use /ip4/<host>/tcp/<port>/p2p/<id>")
        );
    }

    #[test]
    fn building_the_plugin_registers_dial_state() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        let plugin = direct_dial::FriendsPlugin::new(direct_dial::Config::from(None));
        Plugin::build(&plugin, &mut app);
        assert!(
            app.world()
                .get_resource::<direct_dial::state_machine::DialState>()
                .is_some()
        );
    }

    #[test]
    fn corrupt_book_is_quarantined_and_survives_later_saves() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("book.json");
        std::fs::write(&path, b"not json").expect("write");
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        let plugin = direct_dial::FriendsPlugin::new(direct_dial::Config::from(Some(path.clone())));
        Plugin::build(&plugin, &mut app);
        assert_eq!(
            app.world()
                .resource::<direct_dial::state_machine::DialState>()
                .entries,
            Vec::new()
        );
        assert!(
            app.world()
                .resource::<direct_dial::FriendAddressError>()
                .is_some()
        );
        let mut quarantined = path.as_os_str().to_owned();
        quarantined.push(".corrupt");
        let quarantined = std::path::PathBuf::from(quarantined);
        assert_eq!(std::fs::read(&quarantined).expect("read"), b"not json");
        let now = vocabulary::UnixTime::from_secs(10);
        app.world_mut()
            .resource_mut::<direct_dial::state_machine::DialState>()
            .update(
                direct_dial::state_machine::Input::FriendAdded(vocabulary::Peer {
                    id: vocabulary::PeerId::from("alice"),
                    addrs: Vec::new(),
                }),
                now,
            );
        let book = app
            .world()
            .resource::<direct_dial::state_machine::DialState>()
            .to_peer_book();
        book.save_to_file(path.as_path()).expect("save");
        assert_eq!(std::fs::read(&quarantined).expect("read"), b"not json");
        assert_eq!(
            direct_dial::PeerBook::try_from(path.as_path())
                .expect("load")
                .len(),
            1
        );
    }

    #[test]
    fn saved_friends_produce_a_dial_command() {
        let mut book = direct_dial::PeerBook::default();
        assert!(book.add_friend(testing::peer("alice", &["/ip4/127.0.0.1/tcp/4001"])));
        let app = testing::friends_app_with_book(&book);
        let mut app = app.with_frame(direct_dial::state_machine::TICK_INTERVAL);
        app.update();
        app.update();
        assert!(
            !app.world()
                .resource::<Messages<vocabulary::NetCommand>>()
                .is_empty()
        );
    }

    #[test]
    fn failure_maps_to_the_right_peer() {
        let mut book = direct_dial::PeerBook::default();
        assert!(book.add_friend(testing::peer("alice", &["/ip4/127.0.0.1/tcp/4001"])));
        assert!(book.add_friend(testing::peer("bob", &["/ip4/127.0.0.1/tcp/4002"])));
        let mut app = testing::friends_app_with_book(&book);
        app.update();
        app.world_mut()
            .write_message(vocabulary::NetEvent::DialFailed {
                peer_id: vocabulary::PeerId::from("alice"),
                reason: String::from("refused"),
            });
        app.update();
        let state = app
            .world()
            .resource::<direct_dial::state_machine::DialState>();
        let alice_attempts = state
            .entries
            .iter()
            .find(|entry| entry.peer.id == vocabulary::PeerId::from("alice"))
            .map(|entry| entry.failed_attempts)
            .unwrap_or_default();
        let bob_attempts = state
            .entries
            .iter()
            .find(|entry| entry.peer.id == vocabulary::PeerId::from("bob"))
            .map(|entry| entry.failed_attempts)
            .unwrap_or_default();
        assert_eq!(alice_attempts, 1);
        assert_eq!(bob_attempts, 0);
    }

    #[test]
    fn inbound_ephemeral_address_is_not_saved() {
        let mut app = testing::friends_app_with_book(&direct_dial::PeerBook::default());
        let mallory = vocabulary::PeerId::from("mallory");
        app.world_mut()
            .write_message(vocabulary::NetEvent::ConnectionEstablished {
                peer_id: mallory.clone(),
                kind: vocabulary::ConnectionKind::Tcp,
            });
        app.world_mut()
            .write_message(vocabulary::NetEvent::PeerConnected(mallory.clone()));
        app.update();
        let state = app
            .world()
            .resource::<direct_dial::state_machine::DialState>();
        assert_eq!(state.entries, Vec::new());
        let listen = vec![vocabulary::PeerAddr::from("/ip4/10.0.0.5/tcp/4001")];
        app.world_mut()
            .write_message(vocabulary::NetEvent::PeerListenAddrs {
                peer_id: mallory.clone(),
                addrs: listen.clone(),
            });
        app.update();
        let state = app
            .world()
            .resource::<direct_dial::state_machine::DialState>();
        assert_eq!(state.entries.len(), 1);
        assert_eq!(state.entries[0].peer.id, mallory);
        assert_eq!(state.entries[0].peer.addrs, listen);
    }
}

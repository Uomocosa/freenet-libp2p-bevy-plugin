use crate::ui;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::App;
use bevy::prelude::*;
use leyline_protocols::direct_dial as protocols_direct_dial;

#[derive(Debug, Default, Clone, Copy)]
pub struct FriendsUiPlugin;

impl bevy::prelude::Plugin for FriendsUiPlugin {
    fn build(&self, app: &mut App) {
        use ui::direct_dial::bevy_systems as friends;
        app.init_resource::<ui::direct_dial::FriendsDrawerState>();
        app.init_resource::<ButtonInput<KeyCode>>();
        app.init_resource::<bevy::clipboard::Clipboard>();
        app.add_message::<protocols_direct_dial::FriendAddressSubmitted>();
        app.add_systems(
            Startup,
            (
                friends::spawn_friends_drawer,
                friends::spawn_drawer_sections,
            )
                .chain(),
        );
        app.add_systems(Update, friends::close_drawer_on_press);
        app.add_systems(Update, friends::rebuild_friend_list);
        app.add_systems(Update, friends::refresh_friend_counts);
        app.add_systems(Update, friends::gate_add_friend);
        app.add_systems(
            Update,
            (
                friends::handle_add_friend,
                friends::show_friend_address_error,
            )
                .chain(),
        );
        app.add_systems(Update, friends::handle_remove_friend);
        app.add_systems(Update, friends::refresh_own_address);
        app.add_systems(Update, friends::handle_copy_own_address);
        app.add_systems(Update, friends::animate_friends_drawer);
        app.add_systems(Update, friends::animate_copy_toast);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use crate::testing;
    use crate::ui;
    use bevy::prelude::*;
    use bevy::text::EditableText;
    use bevy::time::TimeUpdateStrategy;
    use bevy::ui::InteractionDisabled;
    use bevy::ui::Pressed;

    use leyline_protocols::direct_dial as protocols_direct_dial;
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut app = testing::friends_ui_app();
        app.update();
        let mut drawers = app
            .world_mut()
            .query_filtered::<(), With<ui::direct_dial::FriendsDrawer>>();
        assert_eq!(drawers.iter(app.world()).count(), 1);
        let mut states = app
            .world_mut()
            .query_filtered::<&ui::direct_dial::FriendsDrawerState, ()>();
        assert_eq!(states.iter(app.world()).count(), 1);
    }

    #[test]
    fn friends_ui_plugin_ui_scene_preview() {
        let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ui_preview");
        lele_bevy_preview::scene::Scene {
            name: String::from("friends_ui_plugin"),
            kind: lele_bevy_preview::scene::Kind::Plugin,
            build: |app: &mut App| {
                app.add_message::<protocols_direct_dial::state_machine::Input>();
                app.insert_resource(protocols_direct_dial::OwnShareAddress(Some(
                    protocols_direct_dial::OwnAddress {
                        id: vocabulary::PeerId::from(
                            "12D3KooWG6RuxbaapnwtPga2GDrawEZ9wWUsHGYt78dZ6Lrj99RC",
                        ),
                        short: String::from("12D3Koo...99RC"),
                        full: Some(String::from(
                            "/ip4/127.0.0.1/tcp/4001/p2p/12D3KooWG6RuxbaapnwtPga2GDrawEZ9wWUsHGYt78dZ6Lrj99RC",
                        )),
                    },
                )));
                app.init_resource::<protocols_direct_dial::FriendsView>();
                app.insert_resource(protocols_direct_dial::FriendAddressError(None));
                app.add_systems(Startup, |mut commands: Commands| {
                    commands.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(ui::constants::ROOM_COLOR),
                        children![(
                            Node {
                                position_type: PositionType::Absolute,
                                top: Val::Px(40.0),
                                right: Val::Px(40.0),
                                padding: UiRect::all(Val::Px(12.0)),
                                border_radius: BorderRadius::all(Val::Px(8.0)),
                                ..default()
                            },
                            BackgroundColor(ui::discovery::PANEL_COLOR),
                            children![Text::new("the screen behind the drawer")],
                        )],
                    ));
                });
                app.add_plugins(ui::direct_dial::FriendsUiPlugin);
            },
            states: vec![
                lele_bevy_preview::scene::State {
                    label: String::from("closed"),
                    apply: |_world: &mut World| {},
                },
                lele_bevy_preview::scene::State {
                    label: String::from("open empty"),
                    apply: |world: &mut World| {
                        world.insert_resource(ui::direct_dial::FriendsDrawerState(true));
                        let mut panels = world.query_filtered::<&mut ui::direct_dial::FriendsDrawerSlide, With<ui::direct_dial::FriendsDrawerPanel>>();
                        if let Ok(mut slide) = panels.single_mut(world) {
                            **slide = ui::constants::DRAWER_SLIDE_SECS;
                        }
                    },
                },
                lele_bevy_preview::scene::State {
                    label: String::from("open with three friends"),
                    apply: |world: &mut World| {
                        world.insert_resource(ui::direct_dial::FriendsDrawerState(true));
                        let mut panels = world.query_filtered::<&mut ui::direct_dial::FriendsDrawerSlide, With<ui::direct_dial::FriendsDrawerPanel>>();
                        if let Ok(mut slide) = panels.single_mut(world) {
                            **slide = ui::constants::DRAWER_SLIDE_SECS;
                        }
                        *world.resource_mut::<protocols_direct_dial::FriendsView>() =
                            testing::preview_friends_view();
                    },
                },
                lele_bevy_preview::scene::State {
                    label: String::from("address error shown"),
                    apply: |world: &mut World| {
                        world.insert_resource(ui::direct_dial::FriendsDrawerState(true));
                        let mut panels = world.query_filtered::<&mut ui::direct_dial::FriendsDrawerSlide, With<ui::direct_dial::FriendsDrawerPanel>>();
                        if let Ok(mut slide) = panels.single_mut(world) {
                            **slide = ui::constants::DRAWER_SLIDE_SECS;
                        }
                        *world.resource_mut::<protocols_direct_dial::FriendsView>() =
                            testing::preview_friends_view();
                        **world.resource_mut::<protocols_direct_dial::FriendAddressError>() =
                            Some(String::from(
                                "bad address: use /ip4/<host>/tcp/<port>/p2p/<id>",
                            ));
                    },
                },
            ],
            timeline: None,
        }
        .run(&lele_bevy_preview::preview::Config {
            out_dir: out,
            ..Default::default()
        })
        .expect("preview");
    }

    #[test]
    fn a_blank_address_disables_the_add_friend_button() {
        let mut app = testing::friends_ui_app();
        app.update();
        let type_address = |app: &mut App, typed: &str| {
            let mut inputs = app
                .world_mut()
                .query_filtered::<&mut EditableText, With<ui::direct_dial::FriendAddressInput>>();
            *inputs
                .single_mut(app.world_mut())
                .expect("friend address input") = EditableText::new(typed);
        };
        let disabled = |app: &mut App| {
            let mut buttons = app.world_mut().query_filtered::<(), (
                With<ui::direct_dial::AddFriendButton>,
                With<InteractionDisabled>,
            )>();
            buttons.iter(app.world()).count()
        };
        type_address(&mut app, "   ");
        app.update();
        assert_eq!(disabled(&mut app), 1, "a blank address disables the button");
        type_address(&mut app, "/ip4/1.2.3.4/tcp/4001");
        app.update();
        assert_eq!(disabled(&mut app), 0, "a typed address enables the button");
    }

    #[test]
    fn a_copy_toast_fades_and_then_disappears() {
        let mut app = testing::friends_ui_app();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            200,
        )));
        app.update();
        let toast = app
            .world_mut()
            .spawn((
                ui::direct_dial::CopyToast(0.8),
                TextColor(Color::WHITE),
                BackgroundColor(Color::BLACK),
            ))
            .id();
        app.update();
        let TextColor(fresh) = *app.world().get::<TextColor>(toast).expect("text color");
        assert!(
            (fresh.alpha() - 1.0).abs() < f32::EPSILON,
            "a fresh toast is fully opaque"
        );
        app.update();
        let TextColor(color) = *app.world().get::<TextColor>(toast).expect("text color");
        assert!(color.alpha() < 1.0, "the toast has faded");
        for _ in 0..10 {
            app.update();
        }
        assert!(
            app.world().get_entity(toast).is_err(),
            "the toast despawns when its time is up"
        );
    }

    #[test]
    fn the_copy_chip_needs_a_pressed_chip_and_a_full_address() {
        let mut app = testing::friends_ui_app();
        app.update();
        let toast_count = |app: &mut App| {
            let mut toasts = app
                .world_mut()
                .query_filtered::<(), With<ui::direct_dial::CopyToast>>();
            toasts.iter(app.world()).count()
        };
        assert_eq!(toast_count(&mut app), 0, "an unpressed chip copies nothing");
        let chip = app
            .world_mut()
            .query_filtered::<Entity, With<ui::direct_dial::OwnAddressChip>>()
            .single(app.world())
            .expect("chip");
        app.world_mut().entity_mut(chip).insert(Pressed);
        app.update();
        assert_eq!(
            toast_count(&mut app),
            0,
            "a press before the address is known copies nothing"
        );
        app.insert_resource(protocols_direct_dial::OwnShareAddress(Some(
            protocols_direct_dial::OwnAddress {
                id: vocabulary::PeerId::from("me"),
                short: String::from("12D3Koo...99RC"),
                full: None,
            },
        )));
        app.world_mut().entity_mut(chip).remove::<Pressed>();
        app.world_mut().entity_mut(chip).insert(Pressed);
        app.update();
        assert_eq!(
            toast_count(&mut app),
            0,
            "an address without a full form copies nothing"
        );
    }

    #[test]
    fn friend_rows_show_presence_as_a_dot_and_a_place() {
        let mut app = testing::friends_ui_app();
        app.update();
        *app.world_mut()
            .resource_mut::<protocols_direct_dial::FriendsView>() =
            protocols_direct_dial::FriendsView(vec![
                protocols_direct_dial::FriendView {
                    id: vocabulary::PeerId::from("alice"),
                    name: String::from("alice"),
                    presence: protocols_direct_dial::FriendPresence::Offline,
                },
                protocols_direct_dial::FriendView {
                    id: vocabulary::PeerId::from("bob"),
                    name: String::from("bob"),
                    presence: protocols_direct_dial::FriendPresence::Online,
                },
                protocols_direct_dial::FriendView {
                    id: vocabulary::PeerId::from("carol"),
                    name: String::from("carol"),
                    presence: protocols_direct_dial::FriendPresence::InZone(
                        vocabulary::ZoneName::from("room-7"),
                    ),
                },
            ]);
        app.update();
        let mut rows = app
            .world_mut()
            .query_filtered::<(), With<ui::direct_dial::FriendRow>>();
        assert_eq!(rows.iter(app.world()).count(), 3);
        let mut dots = app
            .world_mut()
            .query_filtered::<&BackgroundColor, With<ui::direct_dial::FriendStatusDot>>();
        let dot_colors: Vec<BackgroundColor> = dots.iter(app.world()).copied().collect();
        assert!(dot_colors.contains(&BackgroundColor(ui::direct_dial::FRIEND_OFFLINE_DOT_COLOR)));
        assert!(dot_colors.contains(&BackgroundColor(ui::discovery::FRIEND_BADGE_COLOR)));
        let mut texts = app.world_mut().query::<&Text>();
        let labels: Vec<&str> = texts.iter(app.world()).map(|text| text.as_str()).collect();
        assert!(labels.contains(&"offline"));
        assert!(labels.contains(&"in lobby"));
        assert!(labels.contains(&"in room-7"));
        *app.world_mut()
            .resource_mut::<protocols_direct_dial::FriendsView>() =
            protocols_direct_dial::FriendsView(vec![protocols_direct_dial::FriendView {
                id: vocabulary::PeerId::from("alice"),
                name: String::from("alice"),
                presence: protocols_direct_dial::FriendPresence::Offline,
            }]);
        app.update();
        let mut rows = app
            .world_mut()
            .query_filtered::<(), With<ui::direct_dial::FriendRow>>();
        assert_eq!(rows.iter(app.world()).count(), 1);
    }

    #[test]
    fn the_friends_header_counts_online_and_total() {
        let mut app = testing::friends_ui_app();
        app.world_mut()
            .remove_resource::<protocols_direct_dial::FriendsView>();
        app.update();
        let header = |app: &mut App| {
            let mut texts = app
                .world_mut()
                .query_filtered::<&Text, With<ui::direct_dial::FriendsCountText>>();
            texts
                .iter(app.world())
                .map(|text| text.as_str().to_string())
                .collect::<Vec<String>>()
        };
        assert_eq!(
            header(&mut app),
            vec![String::from("FRIENDS  0 online / 0")],
            "without the view the header shows zero"
        );
        app.insert_resource(protocols_direct_dial::FriendsView(vec![
            protocols_direct_dial::FriendView {
                id: vocabulary::PeerId::from("alice"),
                name: String::from("alice"),
                presence: protocols_direct_dial::FriendPresence::Offline,
            },
            protocols_direct_dial::FriendView {
                id: vocabulary::PeerId::from("bob"),
                name: String::from("bob"),
                presence: protocols_direct_dial::FriendPresence::Online,
            },
            protocols_direct_dial::FriendView {
                id: vocabulary::PeerId::from("carol"),
                name: String::from("carol"),
                presence: protocols_direct_dial::FriendPresence::InZone(
                    vocabulary::ZoneName::from("room-7"),
                ),
            },
        ]));
        app.update();
        assert_eq!(
            header(&mut app),
            vec![String::from("FRIENDS  2 online / 3")]
        );
    }

    #[test]
    fn the_address_chip_shows_waiting_until_a_full_address_arrives() {
        let mut app = testing::friends_ui_app();
        app.insert_resource(protocols_direct_dial::OwnShareAddress(Some(
            protocols_direct_dial::OwnAddress {
                id: vocabulary::PeerId::from("me"),
                short: String::from("12D3Koo...99RC"),
                full: Some(String::from("/ip4/127.0.0.1/tcp/4001/p2p/me")),
            },
        )));
        app.update();
        let chip_label = |app: &mut App| {
            let mut labels = app
                .world_mut()
                .query_filtered::<&Text, With<ui::direct_dial::OwnAddressText>>();
            labels
                .single(app.world())
                .expect("address chip")
                .as_str()
                .to_string()
        };
        assert_eq!(chip_label(&mut app), "12D3Koo...99RC");
        assert!(!chip_label(&mut app).contains("/ip4/"));
        **app
            .world_mut()
            .resource_mut::<protocols_direct_dial::OwnShareAddress>() =
            Some(protocols_direct_dial::OwnAddress {
                id: vocabulary::PeerId::from("me"),
                short: String::from("12D3Koo...99RC"),
                full: None,
            });
        app.update();
        assert_eq!(chip_label(&mut app), "waiting for network...");
        app.world_mut()
            .remove_resource::<protocols_direct_dial::OwnShareAddress>();
        app.update();
        assert_eq!(chip_label(&mut app), "waiting for network...");
    }
}

#[cfg(test)]
mod build_plugin_tests {
    use crate::testing;
    use crate::ui;
    use bevy::prelude::*;
    use lele_bevy_state_machine::traits::StateMachine;

    use leyline_protocols::direct_dial as protocols_direct_dial;
    use leyline_protocols::time;
    use vocabulary;

    #[test]
    fn test_usage() {
        let mut app = testing::friends_ui_app();
        app.update();
        let mut drawers = app
            .world_mut()
            .query_filtered::<(), With<ui::direct_dial::FriendsDrawer>>();
        assert_eq!(drawers.iter(app.world()).count(), 1);
        let mut states = app
            .world_mut()
            .query_filtered::<&ui::direct_dial::FriendsDrawerState, ()>();
        assert_eq!(states.iter(app.world()).count(), 1);
    }

    #[test]
    fn ui_adds_a_row_through_real_button_and_input() {
        use bevy::text::EditableText;
        use bevy::ui::Pressed;

        let mut app = testing::friends_ui_app();
        app.add_systems(
            Update,
            protocols_direct_dial::bevy_systems::rebuild_friends_view,
        );
        app.update();
        let id = libp2p::PeerId::random();
        let text = format!("/ip4/127.0.0.1/tcp/4001/p2p/{id}");
        {
            let world = app.world_mut();
            let mut inputs = world
                .query_filtered::<&mut EditableText, With<ui::direct_dial::FriendAddressInput>>();
            if let Ok(mut input) = inputs.single_mut(world) {
                *input = EditableText::new(text.clone());
            } else {
                panic!("friend input missing");
            }
        }
        app.update();
        let button = app
            .world_mut()
            .query_filtered::<Entity, With<ui::direct_dial::AddFriendButton>>()
            .single(app.world())
            .expect("add button");
        app.world_mut().entity_mut(button).insert(Pressed);
        app.update();
        let submitted: Vec<protocols_direct_dial::FriendAddressSubmitted> = app
            .world_mut()
            .resource_mut::<Messages<protocols_direct_dial::FriendAddressSubmitted>>()
            .drain()
            .collect();
        assert_eq!(submitted.len(), 1);
        assert_eq!(**submitted[0], text);
        let peer = vocabulary::Peer::try_from(text.as_str()).expect("peer");
        app.world_mut()
            .resource_mut::<protocols_direct_dial::state_machine::DialState>()
            .update(
                protocols_direct_dial::state_machine::Input::FriendAdded(peer),
                time::UnixTime::from_secs(10),
            );
        app.update();
        app.update();
        let mut rows = app
            .world_mut()
            .query_filtered::<(), With<ui::direct_dial::FriendRow>>();
        assert_eq!(rows.iter(app.world()).count(), 1);
    }

    #[test]
    fn the_copy_chip_writes_the_full_address_to_the_clipboard() {
        use bevy::ui::Pressed;

        let mut app = testing::friends_ui_app();
        app.update();
        **app
            .world_mut()
            .resource_mut::<protocols_direct_dial::OwnShareAddress>() =
            Some(protocols_direct_dial::OwnAddress {
                id: vocabulary::PeerId::from("me"),
                short: String::from("12D3Koo...99RC"),
                full: Some(String::from("/ip4/127.0.0.1/tcp/4001/p2p/me")),
            });
        app.update();
        let chip = app
            .world_mut()
            .query_filtered::<Entity, With<ui::direct_dial::OwnAddressChip>>()
            .single(app.world())
            .expect("chip");
        app.world_mut().entity_mut(chip).insert(Pressed);
        app.update();
        let mut toasts = app
            .world_mut()
            .query_filtered::<(), With<ui::direct_dial::CopyToast>>();
        assert_eq!(toasts.iter(app.world()).count(), 1);
    }
}

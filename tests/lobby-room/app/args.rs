use std::path::PathBuf;

use bevy::prelude::*;
use bevy::window::{PresentMode, WindowPosition};
use bevy::winit::{UpdateMode, WinitSettings};
use clap::Parser;
use freenet_libp2p_bevy_plugin::freenet_node;
use freenet_libp2p_bevy_plugin::lobby_room::testing::{LobbyE2EMethods, LobbyFakeNetworkPlugin};
use freenet_libp2p_bevy_plugin::plugin::TransportMode;
use freenet_libp2p_bevy_plugin::testing;
use freenet_libp2p_bevy_plugin::testing::DirectDialE2EMethods;
use freenet_libp2p_bevy_plugin::testing::harness::WindowOrigin;
use freenet_libp2p_bevy_plugin::vocabulary;
use lobby_room::app::{LobbyRoomApp, UiChoice};
use lobby_room::ping::PingPayload;

use crate::e2e_lobby_room::LobbyRoomE2EMethods;
use lobby_room::ring::{RingPeers, spawn_ring_poller};

#[derive(Debug, Parser)]
#[command(name = "lobby_room_e2e")]
pub struct Args {
    #[arg(long)]
    pub username: String,
    #[arg(long)]
    pub token: Option<String>,
    #[arg(long, default_value = "both", value_parser = |raw: &str| raw.parse::<TransportMode>())]
    pub transport: TransportMode,
    #[arg(long, value_enum, default_value = "default")]
    pub ui: UiChoice,
    #[arg(long)]
    pub room_ping: bool,
    #[arg(long)]
    pub freenet_node_dir: Option<PathBuf>,
    #[arg(long, value_parser = |raw: &str| raw.parse::<freenet_node::Gateway>())]
    pub freenet_gateway: Option<freenet_node::Gateway>,
    #[arg(long)]
    pub peer_book_file: Option<PathBuf>,
    #[arg(long, default_value = "mainnet", value_parser = |raw: &str| raw.parse::<testing::Network>())]
    pub network: testing::Network,
    #[arg(long)]
    pub e2e_port: u16,
    #[arg(long)]
    pub window_position: Option<WindowOrigin>,
}

impl Args {
    pub fn init_tracing() {
        let filter = tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
        tracing_subscriber::fmt()
            .with_env_filter(filter)
            .with_ansi(false)
            .init();
    }

    pub fn run(&self, ws_port: u16, game: &vocabulary::GameId) -> AppExit {
        let mut window = LobbyRoomApp::primary_window(&self.username);
        window.present_mode = PresentMode::AutoNoVsync;
        if let Some(origin) = self.window_position {
            window.position = WindowPosition::At(origin.0);
        }
        let mut app = App::new();
        app.add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(window),
            ..default()
        }))
        .insert_resource(WinitSettings {
            focused_mode: UpdateMode::Continuous,
            unfocused_mode: UpdateMode::Continuous,
        });
        let ring = RingPeers::new();
        if matches!(self.network, testing::Network::Local) {
            ring.set(1);
        } else {
            spawn_ring_poller(ws_port, ring.clone());
        }
        app.insert_resource(ring);
        app.add_systems(Update, freenet_libp2p_bevy_plugin::lobby_room::testing::bevy_systems::log_connected_room_member_count);
        let fake =
            testing::FakeNetworkPlugin::<PingPayload>::from(&testing::NetworkArgs(self.network));
        let lobby = LobbyFakeNetworkPlugin::new(&fake);
        app.add_plugins((fake, lobby));
        app.add_plugins(LobbyRoomApp {
            username: vocabulary::Username::from(self.username.clone()),
            game: game.clone(),
            transport: self.transport,
            peer_book_file: self.peer_book_file.clone(),
            freenet_port: ws_port,
            room_ping: self.room_ping,
            ui: self.ui,
        });
        app.add_plugins(
            testing::E2EDriverPlugin::new(self.e2e_port)
                .with(LobbyE2EMethods)
                .with(DirectDialE2EMethods::<PingPayload>::default())
                .with(LobbyRoomE2EMethods),
        );
        app.run()
    }
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::Args;

    #[test]
    fn test_usage() {
        let args = Args::try_parse_from([
            "lobby_room_e2e",
            "--username",
            "alice",
            "--e2e-port",
            "15710",
            "--room-ping",
            "--freenet-gateway",
            "127.0.0.1:31337,0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        ])
        .expect("args");
        assert!(args.room_ping);
        assert_eq!(args.e2e_port, 15710);
        assert!(args.freenet_gateway.is_some());
    }
}

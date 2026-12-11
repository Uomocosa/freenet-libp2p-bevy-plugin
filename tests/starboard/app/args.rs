use std::path::PathBuf;
use std::time::Duration;

use bevy::prelude::*;
use bevy::window::{PresentMode, WindowPosition};
use bevy::winit::{UpdateMode, WinitSettings};
use clap::Parser;
use leyline_e2e_orchestrator::testing::DirectDialE2EMethods;
use leyline_e2e_orchestrator::testing::E2EDriverPlugin;
use leyline_libp2p::testing::FakeNetworkPlugin;
use leyline_protocols::testing;
use lobby_room_plugin::discovery;
use lobby_room_plugin::freenet_node;
use lobby_room_plugin::plugin::{self, TransportMode};
use lobby_room_plugin::replica_sync;
use lobby_room_plugin::vocabulary;
use starboard::starboard::app::StarboardApp;
use starboard::starboard::room::CursorUpdate;

use crate::e2e_starboard::StarboardE2EMethods;
use leyline_e2e_orchestrator::testing::harness::WindowOrigin;

#[derive(Debug, Parser)]
#[command(name = "starboard_e2e")]
pub struct Args {
    #[arg(long)]
    pub username: String,
    #[arg(long)]
    pub token: Option<String>,
    #[arg(long, default_value = "both", value_parser = |raw: &str| raw.parse::<TransportMode>())]
    pub transport: TransportMode,
    #[arg(long)]
    pub freenet_node_dir: Option<PathBuf>,
    #[arg(long, value_parser = |raw: &str| raw.parse::<freenet_node::Gateway>())]
    pub freenet_gateway: Option<freenet_node::Gateway>,
    #[arg(long)]
    pub identity_file: Option<PathBuf>,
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
        let keypair = match self
            .identity_file
            .as_deref()
            .map(plugin::SavedKeypair::try_from)
        {
            Some(Ok(keypair)) => Some(keypair),
            Some(Err(error)) => {
                eprintln!("identity file: {error}");
                return AppExit::error();
            }
            None => None,
        };
        let game_app = StarboardApp {
            username: vocabulary::Username::from(self.username.clone()),
            game: game.clone(),
            transport: self.transport,
            keypair,
            peer_book_file: self.peer_book_file.clone(),
            freenet_port: ws_port,
            lease: discovery::HolderHeartbeatIntervals {
                interval_between_heartbeats: Duration::from_secs(30),
                ttl: Duration::from_secs(90),
                remote_clock_skew_margin: Duration::from_mins(10),
            },
            history: replica_sync::HistoryConfig {
                write_interval: Duration::from_secs(30),
                record_ttl: Duration::from_mins(10),
                ..replica_sync::HistoryConfig::default()
            },
        };
        let mut app = App::new();
        let mut window = StarboardApp::primary_window(&self.username);
        window.present_mode = PresentMode::AutoNoVsync;
        if let Some(origin) = self.window_position {
            window.position = WindowPosition::At(origin.0);
        }
        app.add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(window),
            ..default()
        }))
        .insert_resource(WinitSettings {
            focused_mode: UpdateMode::Continuous,
            unfocused_mode: UpdateMode::Continuous,
        });
        let fake = FakeNetworkPlugin::<CursorUpdate>::from(&testing::NetworkArgs(self.network));
        let lobby = lobby_room_plugin::testing::LobbyFakeNetworkPlugin::new(&fake);
        app.add_plugins((fake, lobby))
            .add_plugins(game_app)
            .add_plugins(
                E2EDriverPlugin::new(self.e2e_port)
                    .with(lobby_room_plugin::testing::LobbyE2EMethods)
                    .with(DirectDialE2EMethods::<CursorUpdate>::default())
                    .with(StarboardE2EMethods),
            );
        app.run()
    }
}

#[path = "__traits__/mod.rs"]
pub mod traits;

pub mod message_codec;
pub use message_codec::MessageCodec;

pub mod behaviour;
pub use behaviour::Behaviour;

pub mod zone_history_record_kind;
pub use zone_history_record_kind::ZoneHistoryRecordKind;

pub mod history_key_prefix;
pub use history_key_prefix::HistoryKeyPrefix;

pub mod chunked_snapshot;
pub use chunked_snapshot::ChunkedSnapshot;

pub mod transport_mode;
pub use transport_mode::TransportMode;

pub mod connection_kind;
pub use connection_kind::ConnectionKind;

pub mod mdns_mode;
pub use mdns_mode::MdnsMode;

pub mod libp2p_command;
pub use libp2p_command::Libp2pCommand;

pub mod runner_config;
pub use runner_config::RunnerConfig;

pub mod libp2p_driver;
pub use libp2p_driver::Libp2pDriver;

#[path = "__basic__/mod.rs"]
mod basic;

pub use basic::constants::*;
pub use basic::enums::{
    ChunkError, Command, Event, P2PSet, PeerConnectionStatus, SnapshotRequest, SnapshotResponse,
};
pub use basic::messages::Libp2pEvent;
pub use basic::newtypes::{ChunkIndex, ContentHash, HistoryByteCount, ReplyId};
pub use basic::resources::{
    CommandSender, DriverOverride, EventReceiver, Libp2pCommandSender, LocalPeer, ObservedAddr,
};
pub use basic::structs::{DriverEnds, HistoryChunkId, HistoryManifest};

mod swarm_channels;
pub use swarm_channels::SwarmChannels;

pub mod gossipsub_config;
pub use gossipsub_config::GossipsubConfig;

pub(crate) mod swarm_loop;

pub mod swarm_loop_state;
pub use swarm_loop_state::SwarmLoopState;

pub mod pending_commands;
pub use pending_commands::PendingCommands;

pub mod pending_events;
pub use pending_events::PendingEvents;

pub mod ready_channel;
pub use ready_channel::ReadyChannel;

pub mod libp2p_event_channel;
pub use libp2p_event_channel::Libp2pEventChannel;

#[cfg(feature = "testing")]
mod swarm_task_override;
#[cfg(feature = "testing")]
pub use swarm_task_override::SwarmTaskOverride;

#[path = "__bevy_systems__/mod.rs"]
pub mod bevy_systems;

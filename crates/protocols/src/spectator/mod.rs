mod spectated;
pub use spectated::Spectated;

mod spectate_slot;
pub use spectate_slot::SpectateSlot;

mod spectate_freshness;
pub use spectate_freshness::SpectateFreshness;

mod bootstrap_outcome;
pub use bootstrap_outcome::BootstrapOutcome;

mod in_zone_input;
pub use in_zone_input::InZoneInput;

mod in_zone_output;
pub use in_zone_output::InZoneOutput;

mod machine_input;
pub use machine_input::MachineInput;

mod machine_output;
pub use machine_output::MachineOutput;

mod watched_game;
pub use watched_game::WatchedGame;

mod machine_inbox;
pub use machine_inbox::MachineInbox;

mod audience;
pub use audience::Audience;

mod history_bootstrap;
pub use history_bootstrap::{HistoryBootstrap, PendingHistory};

mod in_zone;
pub use in_zone::InZone;

mod plugin;
pub use plugin::SpectatorPlugin;

mod machine;
pub use machine::Machine;

pub mod state_machine;
pub use state_machine::SpectateCommand;

#[path = "__bevy_systems__/mod.rs"]
pub mod bevy_systems;

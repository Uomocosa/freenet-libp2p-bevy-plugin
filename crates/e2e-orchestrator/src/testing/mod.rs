pub use freenet_libp2p_bevy_core::testing::*;

#[path = "__app__/mod.rs"]
pub mod app;

#[path = "__basic__/mod.rs"]
mod basic;

#[path = "__fakes__/mod.rs"]
pub mod fakes;

#[path = "__fixtures__/mod.rs"]
pub mod fixtures;

#[path = "__app__/__bevy_systems__/mod.rs"]
pub mod bevy_systems;

#[path = "__fakes__/test_doubles/__traits__/mod.rs"]
pub mod traits;

pub use app::e2e_driver_app::e2e_driver_app;
pub use app::e2e_driver_plugin::E2EDriverPlugin;
pub use app::harness;

pub use basic::enums::{KeyStep, KeyStepError, PointerStep, SyntheticInput};
pub use basic::newtypes::{EscapePresses, Millis, PointerSpeed, RepeatCount, TypedText};
pub use basic::structs::{
    CursorTarget, DirectDialBookEntry, DirectDialStatus, KeyEvent, PointerPath, Seen,
};

pub use fakes::direct_dial_e2e_methods::DirectDialE2EMethods;
pub use fakes::probe::Probe;
pub use fakes::stub_board::StubBoard;
pub use fakes::synthetic_input_queue::SyntheticInputQueue;

pub use fixtures::board_status::board_status;
pub use fixtures::local_board::local_board;
pub use fixtures::recorded_key_step::RecordedKeyStep;

use bevy::prelude::Color;
use lobby_room_plugin::spectator;

use crate::starboard;

pub struct SlotRenderConfig {
    pub slot: spectator::SpectateSlot,
    pub layer: usize,
    pub camera_order: isize,
    pub board_side: f32,
    pub backdrop: Color,
    pub placement: starboard::render::CursorPlacement,
    pub labels: starboard::render::CursorLabelKind,
}

// no test_usage necessary

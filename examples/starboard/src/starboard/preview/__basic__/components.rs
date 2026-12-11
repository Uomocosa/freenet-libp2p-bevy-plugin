use bevy::prelude::Component;
use derive_more::Deref;
use lobby_room_plugin::spectator;
use lobby_room_plugin::vocabulary;

#[derive(Component, Deref)]
pub struct SlotCamera(pub spectator::SpectateSlot);

#[derive(Component, Deref)]
pub struct SlotBoardSprite(pub spectator::SpectateSlot);

#[derive(Component, Debug, Clone, PartialEq, Eq, Deref)]
pub struct FriendHighlight(pub vocabulary::PeerId);

// no test_usage necessary

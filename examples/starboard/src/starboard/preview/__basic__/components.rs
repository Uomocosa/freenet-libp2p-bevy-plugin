use bevy::prelude::Component;
use derive_more::Deref;
use freenet_libp2p_bevy_plugin::lobby_room::spectator;
use freenet_libp2p_bevy_plugin::vocabulary;

#[derive(Component, Deref)]
pub struct SlotCamera(pub spectator::SpectateSlot);

#[derive(Component, Deref)]
pub struct SlotBoardSprite(pub spectator::SpectateSlot);

#[derive(Component, Debug, Clone, PartialEq, Eq, Deref)]
pub struct FriendHighlight(pub vocabulary::PeerId);

// no test_usage necessary

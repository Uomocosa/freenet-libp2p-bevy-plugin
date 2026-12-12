/// Whether a zone may still be held: it is still listed, and other peers hold its history.
///
/// A zone whose liveness is `false` on both counts can be dropped: nobody lists it
/// any more and no other peer could serve its history.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "bevy", derive(bevy_ecs::component::Component))]
pub struct ZoneLiveness {
    pub is_zone_still_listed: bool,
    pub has_other_history_holders: bool,
}

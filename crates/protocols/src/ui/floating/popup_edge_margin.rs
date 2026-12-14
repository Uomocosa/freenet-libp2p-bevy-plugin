use derive_more::Deref;

#[derive(Debug, Clone, Copy, PartialEq, Deref)]
pub struct PopupEdgeMargin(pub f32);

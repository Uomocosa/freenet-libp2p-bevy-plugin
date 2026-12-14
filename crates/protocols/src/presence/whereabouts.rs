use vocabulary;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Whereabouts {
    pub zone: vocabulary::Zone,
    pub display_name: Option<vocabulary::Username>,
}

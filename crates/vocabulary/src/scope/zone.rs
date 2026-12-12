use crate::ZoneName;

/// The visibility scope a conversation belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Zone {
    Global,
    Restricted(ZoneName),
}

impl Zone {
    #[must_use]
    pub const fn restricted(&self) -> Option<&ZoneName> {
        match self {
            Self::Global => None,
            Self::Restricted(name) => Some(name),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Zone;
    use crate::ZoneName;

    #[test]
    fn test_usage() {
        let name = ZoneName::from("zone-a");
        assert_eq!(Zone::Global.restricted(), None);
        assert_eq!(Zone::Restricted(name.clone()).restricted(), Some(&name));
    }
}

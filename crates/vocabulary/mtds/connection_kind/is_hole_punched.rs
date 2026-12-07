use crate::ConnectionKind;

#[must_use]
pub fn is_hole_punched(kinds: &[ConnectionKind]) -> bool {
    let mut seen_relayed = false;
    let mut hole_punched = false;
    for kind in kinds {
        match kind {
            ConnectionKind::Relayed => seen_relayed = true,
            ConnectionKind::Tcp | ConnectionKind::Quic if seen_relayed => {
                hole_punched = true;
            }
            ConnectionKind::Tcp | ConnectionKind::Quic => {}
        }
    }
    hole_punched
}

#[cfg(test)]
mod tests {
    use super::is_hole_punched;
    use crate::ConnectionKind;

    #[test]
    fn test_usage() {
        assert!(is_hole_punched(&[
            ConnectionKind::Relayed,
            ConnectionKind::Tcp
        ]));
        assert!(!is_hole_punched(&[ConnectionKind::Tcp]));
        assert!(!is_hole_punched(&[ConnectionKind::Relayed]));
    }
}

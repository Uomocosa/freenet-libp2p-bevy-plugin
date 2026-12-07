use crate::ConnectionKind;

#[must_use]
pub fn render_history(kinds: &[ConnectionKind]) -> String {
    if kinds.is_empty() {
        return "none".to_string();
    }
    let mut names: Vec<&str> = Vec::new();
    for kind in kinds {
        let name = match kind {
            ConnectionKind::Tcp => "Tcp",
            ConnectionKind::Quic => "Quic",
            ConnectionKind::Relayed => "Relayed",
        };
        names.push(name);
    }
    let mut text = names.join(", ");
    if ConnectionKind::is_hole_punched(kinds) {
        text.push_str(" hole-punched");
    }
    text
}

#[cfg(test)]
mod tests {
    use super::render_history;
    use crate::ConnectionKind;

    #[test]
    fn test_usage() {
        assert_eq!(render_history(&[]), "none".to_string());
        assert_eq!(render_history(&[ConnectionKind::Tcp]), "Tcp".to_string());
        assert!(
            render_history(&[ConnectionKind::Relayed, ConnectionKind::Quic])
                .contains("hole-punched")
        );
    }
}

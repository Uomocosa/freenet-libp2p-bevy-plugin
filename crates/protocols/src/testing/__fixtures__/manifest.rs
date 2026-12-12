use vocabulary;

#[must_use]
pub fn manifest(prefix: &str) -> vocabulary::ZoneHistoryRecordKind {
    vocabulary::ZoneHistoryRecordKind::Manifest(vocabulary::HistoryKeyPrefix::from(prefix))
}

#[cfg(test)]
mod tests {
    use super::manifest;
    use vocabulary;

    #[test]
    fn test_usage() {
        assert!(matches!(
            manifest("abc"),
            vocabulary::ZoneHistoryRecordKind::Manifest(_)
        ));
    }
}

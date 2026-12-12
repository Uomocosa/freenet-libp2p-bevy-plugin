use vocabulary;

#[must_use]
pub fn hashes(entries: &[(u32, u64)]) -> vocabulary::ReplicaSliceContentHashes {
    entries
        .iter()
        .map(|(index, hash)| {
            (
                vocabulary::ReplicaSliceIndex(*index),
                vocabulary::ReplicaSliceContentHash(*hash),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {

    use super::hashes;
    use vocabulary;

    #[test]
    fn test_usage() {
        assert_eq!(
            hashes(&[(0, 1), (2, 3)]),
            vec![
                (
                    vocabulary::ReplicaSliceIndex(0),
                    vocabulary::ReplicaSliceContentHash(1),
                ),
                (
                    vocabulary::ReplicaSliceIndex(2),
                    vocabulary::ReplicaSliceContentHash(3),
                ),
            ]
        );
    }
}

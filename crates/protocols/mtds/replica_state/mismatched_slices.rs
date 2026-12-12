use std::collections::BTreeMap;
use vocabulary;

#[must_use]
pub fn mismatched_slices(
    local: &vocabulary::ReplicaSliceContentHashes,
    remote: &vocabulary::ReplicaSliceContentHashes,
) -> Vec<vocabulary::ReplicaSliceIndex> {
    let local_hash_by_index: BTreeMap<_, _> = local.iter().copied().collect();
    remote
        .iter()
        .filter(|(index, hash)| local_hash_by_index.get(index) != Some(hash))
        .map(|(index, _)| *index)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::mismatched_slices;
    use vocabulary;

    #[test]
    fn test_usage() {
        let local = vec![
            (
                vocabulary::ReplicaSliceIndex(0),
                vocabulary::ReplicaSliceContentHash(10),
            ),
            (
                vocabulary::ReplicaSliceIndex(1),
                vocabulary::ReplicaSliceContentHash(11),
            ),
            (
                vocabulary::ReplicaSliceIndex(3),
                vocabulary::ReplicaSliceContentHash(13),
            ),
        ];
        let remote = vec![
            (
                vocabulary::ReplicaSliceIndex(0),
                vocabulary::ReplicaSliceContentHash(10),
            ),
            (
                vocabulary::ReplicaSliceIndex(1),
                vocabulary::ReplicaSliceContentHash(99),
            ),
            (
                vocabulary::ReplicaSliceIndex(2),
                vocabulary::ReplicaSliceContentHash(12),
            ),
        ];
        assert_eq!(
            mismatched_slices(&local, &remote),
            vec![
                vocabulary::ReplicaSliceIndex(1),
                vocabulary::ReplicaSliceIndex(2)
            ]
        );
    }

    #[test]
    fn equal_hashes_have_no_mismatch() {
        let both = vec![
            (
                vocabulary::ReplicaSliceIndex(0),
                vocabulary::ReplicaSliceContentHash(10),
            ),
            (
                vocabulary::ReplicaSliceIndex(5),
                vocabulary::ReplicaSliceContentHash(15),
            ),
        ];
        assert_eq!(mismatched_slices(&both, &both), Vec::new());
    }

    #[test]
    fn a_slice_only_we_hold_is_not_fetched() {
        let local = vec![(
            vocabulary::ReplicaSliceIndex(4),
            vocabulary::ReplicaSliceContentHash(14),
        )];
        assert_eq!(mismatched_slices(&local, &Vec::new()), Vec::new());
    }
}

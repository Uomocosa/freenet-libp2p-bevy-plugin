use std::collections::BTreeMap;

use crate::replica_sync;

#[must_use]
pub fn mismatched_slices(
    local: &replica_sync::ReplicaSliceContentHashes,
    remote: &replica_sync::ReplicaSliceContentHashes,
) -> Vec<replica_sync::ReplicaSliceIndex> {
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
    use crate::replica_sync;

    #[test]
    fn test_usage() {
        let local = vec![
            (
                replica_sync::ReplicaSliceIndex(0),
                replica_sync::ReplicaSliceContentHash(10),
            ),
            (
                replica_sync::ReplicaSliceIndex(1),
                replica_sync::ReplicaSliceContentHash(11),
            ),
            (
                replica_sync::ReplicaSliceIndex(3),
                replica_sync::ReplicaSliceContentHash(13),
            ),
        ];
        let remote = vec![
            (
                replica_sync::ReplicaSliceIndex(0),
                replica_sync::ReplicaSliceContentHash(10),
            ),
            (
                replica_sync::ReplicaSliceIndex(1),
                replica_sync::ReplicaSliceContentHash(99),
            ),
            (
                replica_sync::ReplicaSliceIndex(2),
                replica_sync::ReplicaSliceContentHash(12),
            ),
        ];
        assert_eq!(
            mismatched_slices(&local, &remote),
            vec![
                replica_sync::ReplicaSliceIndex(1),
                replica_sync::ReplicaSliceIndex(2)
            ]
        );
    }

    #[test]
    fn equal_hashes_have_no_mismatch() {
        let both = vec![
            (
                replica_sync::ReplicaSliceIndex(0),
                replica_sync::ReplicaSliceContentHash(10),
            ),
            (
                replica_sync::ReplicaSliceIndex(5),
                replica_sync::ReplicaSliceContentHash(15),
            ),
        ];
        assert_eq!(mismatched_slices(&both, &both), Vec::new());
    }

    #[test]
    fn a_slice_only_we_hold_is_not_fetched() {
        let local = vec![(
            replica_sync::ReplicaSliceIndex(4),
            replica_sync::ReplicaSliceContentHash(14),
        )];
        assert_eq!(mismatched_slices(&local, &Vec::new()), Vec::new());
    }
}

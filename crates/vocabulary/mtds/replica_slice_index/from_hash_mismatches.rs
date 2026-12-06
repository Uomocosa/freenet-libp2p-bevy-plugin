use std::collections::BTreeMap;

use crate::ReplicaSliceContentHashes;
use crate::ReplicaSliceIndex;

#[must_use]
pub fn from_hash_mismatches(
    local: &ReplicaSliceContentHashes,
    remote: &ReplicaSliceContentHashes,
) -> Vec<ReplicaSliceIndex> {
    let local_hash_by_index: BTreeMap<_, _> = local.iter().copied().collect();
    remote
        .iter()
        .filter(|(index, hash)| local_hash_by_index.get(index) != Some(hash))
        .map(|(index, _)| *index)
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::ReplicaSliceContentHash;
    use crate::ReplicaSliceIndex;

    #[test]
    fn test_usage() {
        let local = vec![
            (ReplicaSliceIndex(0), ReplicaSliceContentHash(10)),
            (ReplicaSliceIndex(1), ReplicaSliceContentHash(11)),
            (ReplicaSliceIndex(3), ReplicaSliceContentHash(13)),
        ];
        let remote = vec![
            (ReplicaSliceIndex(0), ReplicaSliceContentHash(10)),
            (ReplicaSliceIndex(1), ReplicaSliceContentHash(99)),
            (ReplicaSliceIndex(2), ReplicaSliceContentHash(12)),
        ];
        assert_eq!(
            ReplicaSliceIndex::from_hash_mismatches(&local, &remote),
            vec![ReplicaSliceIndex(1), ReplicaSliceIndex(2)]
        );
    }

    #[test]
    fn equal_hashes_have_no_mismatch() {
        let both = vec![
            (ReplicaSliceIndex(0), ReplicaSliceContentHash(10)),
            (ReplicaSliceIndex(5), ReplicaSliceContentHash(15)),
        ];
        assert_eq!(
            ReplicaSliceIndex::from_hash_mismatches(&both, &both),
            Vec::new()
        );
    }

    #[test]
    fn a_slice_only_we_hold_is_not_fetched() {
        let local = vec![(ReplicaSliceIndex(4), ReplicaSliceContentHash(14))];
        assert_eq!(
            ReplicaSliceIndex::from_hash_mismatches(&local, &Vec::new()),
            Vec::new()
        );
    }
}

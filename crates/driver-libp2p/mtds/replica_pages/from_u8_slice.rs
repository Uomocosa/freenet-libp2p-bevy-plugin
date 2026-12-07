use std::collections::BTreeMap;

use crate::swarm;
use freenet_libp2p_bevy_core::p2p;

pub fn from_u8_slice(data: &[u8]) -> swarm::swarm_loop::ReplicaPages {
    let mut pages: BTreeMap<u32, Vec<u8>> = data
        .chunks(p2p::REPLICA_PAGE_BYTES)
        .enumerate()
        .map(|(index, chunk)| (u32::try_from(index).unwrap_or_default(), chunk.to_vec()))
        .collect();
    if pages.is_empty() {
        pages.insert(0, Vec::new());
    }
    let total = u32::try_from(pages.len()).unwrap_or_default();
    swarm::swarm_loop::ReplicaPages { total, pages }
}

#[cfg(test)]
mod tests {
    use super::from_u8_slice;

    #[test]
    fn test_usage() {
        let pages = from_u8_slice(&vec![1; 120 * 1024]);
        assert_eq!(pages.total, 3);
        assert_eq!(pages.page(2).map_or(0, |page| page.len()), 24 * 1024);
        let empty = from_u8_slice(&[]);
        assert_eq!(empty.total, 1);
        assert_eq!(empty.page(0), Some(Vec::new()));
    }
}

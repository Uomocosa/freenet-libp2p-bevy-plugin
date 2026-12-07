use std::collections::BTreeMap;

use atomic_delegate_macros::atomic_delegates;

#[derive(Clone, Default)]
pub struct ReplicaPages {
    pub(crate) total: u32,
    pub(crate) pages: BTreeMap<u32, Vec<u8>>,
}

#[atomic_delegates]
impl From<&[u8]> for ReplicaPages {
    fn from(data: &[u8]) -> Self {}
}

#[rustfmt::skip]
impl ReplicaPages {
    pub fn next_missing(&self) -> Option<u32> { (0..self.total).find(|index| !self.pages.contains_key(index)) }
    pub fn page(&self, page: u32) -> Option<Vec<u8>> { self.pages.get(&page).cloned() }
}

#[atomic_delegates]
impl ReplicaPages {
    pub fn insert(&mut self, page: u32, total: u32, data: Vec<u8>) {}
    pub fn join(&self) -> Option<Vec<u8>> {}
}

#[cfg(test)]
mod tests {

    use crate::swarm;

    #[test]
    fn test_usage() {
        let data: Vec<u8> = (0..120 * 1024)
            .map(|index| u8::try_from(index % 251).expect("byte"))
            .collect();
        let pages = swarm::swarm_loop::ReplicaPages::from(data.as_slice());
        assert_eq!(pages.total, 3);
        assert_eq!(pages.page(0).map_or(0, |page| page.len()), 48 * 1024);
        assert_eq!(pages.page(1).map_or(0, |page| page.len()), 48 * 1024);
        assert_eq!(pages.page(2).map_or(0, |page| page.len()), 24 * 1024);
        assert_eq!(pages.join(), Some(data));
        let empty = swarm::swarm_loop::ReplicaPages::from([].as_slice());
        assert_eq!(empty.total, 1);
        assert_eq!(empty.page(0), Some(Vec::new()));
    }
}

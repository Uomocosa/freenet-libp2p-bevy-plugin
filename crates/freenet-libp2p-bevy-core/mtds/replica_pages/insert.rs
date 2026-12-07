use crate::p2p;

pub fn insert(pages: &mut p2p::swarm_loop::ReplicaPages, page: u32, total: u32, data: Vec<u8>) {
    pages.total = total;
    pages.pages.insert(page, data);
}

#[cfg(test)]
mod tests {
    use crate::p2p;

    use super::insert;

    #[test]
    fn test_usage() {
        let mut pages = p2p::swarm_loop::ReplicaPages::default();
        insert(&mut pages, 1, 3, vec![2]);
        assert_eq!(pages.total, 3);
        assert_eq!(pages.next_missing(), Some(0));
    }
}

use crate::swarm;

pub fn insert(pages: &mut swarm::swarm_loop::ReplicaPages, page: u32, total: u32, data: Vec<u8>) {
    pages.total = total;
    pages.pages.insert(page, data);
}

#[cfg(test)]
mod tests {

    use super::insert;
    use crate::swarm;

    #[test]
    fn test_usage() {
        let mut pages = swarm::swarm_loop::ReplicaPages::default();
        insert(&mut pages, 1, 3, vec![2]);
        assert_eq!(pages.total, 3);
        assert_eq!(pages.next_missing(), Some(0));
    }
}

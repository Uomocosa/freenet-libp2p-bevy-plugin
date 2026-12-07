use crate::swarm;

pub fn join(pages: &swarm::swarm_loop::ReplicaPages) -> Option<Vec<u8>> {
    let total = usize::try_from(pages.total).ok()?;
    if total == 0 || pages.pages.len() != total {
        return None;
    }
    let mut joined = Vec::new();
    for index in 0..pages.total {
        joined.extend_from_slice(pages.pages.get(&index)?);
    }
    Some(joined)
}

#[cfg(test)]
mod tests {

    use super::join;
    use crate::swarm;

    #[test]
    fn test_usage() {
        let data: Vec<u8> = (0..120 * 1024)
            .map(|index| u8::try_from(index % 251).expect("byte"))
            .collect();
        let pages = swarm::swarm_loop::ReplicaPages::from(data.as_slice());
        assert_eq!(join(&pages), Some(data));
        let mut incomplete =
            swarm::swarm_loop::ReplicaPages::from(vec![7u8; 100 * 1024].as_slice());
        incomplete.pages.remove(&2);
        assert_eq!(join(&incomplete), None);
    }
}

use vocabulary;

#[must_use]
pub fn dialable(peer: &vocabulary::Peer) -> vocabulary::Peer {
    vocabulary::Peer {
        id: peer.id.clone(),
        addrs: peer
            .addrs
            .iter()
            .map(|addr| vocabulary::PeerAddr(addr.replace("/ip4/0.0.0.0/", "/ip4/127.0.0.1/")))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use crate::testing;
    use vocabulary;

    use super::dialable;

    #[test]
    fn test_usage() {
        let peer = testing::peer("a", &["/ip4/0.0.0.0/tcp/5001"]);
        let dialed = dialable(&peer);
        assert_eq!(dialed.id, peer.id);
        assert_eq!(
            dialed.addrs,
            vec![vocabulary::PeerAddr::from("/ip4/127.0.0.1/tcp/5001")]
        );
    }
}

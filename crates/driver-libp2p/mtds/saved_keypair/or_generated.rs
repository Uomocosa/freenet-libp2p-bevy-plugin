use crate::plugin;

pub fn or_generated(saved: Option<&plugin::SavedKeypair>) -> libp2p::identity::Keypair {
    let configured = saved.map(|saved| (**saved).clone());
    configured.unwrap_or_else(libp2p::identity::Keypair::generate_ed25519)
}

#[cfg(test)]
mod tests {

    use super::or_generated;
    use crate::plugin;

    #[test]
    fn test_usage() {
        let generated = or_generated(None);
        let dir = tempfile::tempdir().expect("tempdir");
        let saved = plugin::SavedKeypair::try_from(dir.path().join("id.identity").as_path())
            .expect("saved");
        let expected = saved.public().to_peer_id();
        let reused = or_generated(Some(&saved));
        assert_eq!(reused.public().to_peer_id(), expected);
        assert_ne!(
            generated.public().to_peer_id(),
            reused.public().to_peer_id()
        );
    }
}

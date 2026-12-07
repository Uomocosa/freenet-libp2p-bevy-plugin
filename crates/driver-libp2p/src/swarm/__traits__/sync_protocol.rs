use libp2p::StreamProtocol;

use freenet_libp2p_bevy_core::identity;

pub trait SyncProtocol {
    fn sync_protocol(&self) -> Result<StreamProtocol, String>;
}

#[rustfmt::skip]
impl SyncProtocol for identity::GameId {
    fn sync_protocol(&self) -> Result<StreamProtocol, String> {
        StreamProtocol::try_from_owned(format!("/{}/replica-sync/2", self.as_str())).map_err(|error| error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::SyncProtocol;
    use freenet_libp2p_bevy_core::identity;

    #[test]
    fn test_usage() {
        let protocol = identity::GameId::from("game")
            .sync_protocol()
            .expect("valid protocol");
        assert_eq!(protocol.as_ref(), "/game/replica-sync/2");
    }
}

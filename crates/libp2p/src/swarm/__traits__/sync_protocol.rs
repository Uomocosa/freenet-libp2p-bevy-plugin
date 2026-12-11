use libp2p::StreamProtocol;

use vocabulary;

pub trait SyncProtocol {
    fn sync_protocol(&self) -> Result<StreamProtocol, String>;
}

#[rustfmt::skip]
impl SyncProtocol for vocabulary::GameId {
    fn sync_protocol(&self) -> Result<StreamProtocol, String> {
        StreamProtocol::try_from_owned(format!("/{}/replica-sync/2", self.as_str())).map_err(|error| error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::SyncProtocol;
    use vocabulary;

    #[test]
    fn test_usage() {
        let protocol = vocabulary::GameId::from("game")
            .sync_protocol()
            .expect("valid protocol");
        assert_eq!(protocol.as_ref(), "/game/replica-sync/2");
    }
}

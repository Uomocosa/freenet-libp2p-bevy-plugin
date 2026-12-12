use serde::Serialize;
use serde::de::DeserializeOwned;

/// The bounds a game's own data must meet to ride inside `Outgoing`/`Incoming`:
/// serde both ways, `Clone`, `Send + Sync + 'static`. Blanket-implemented,
/// nothing implements it by hand.
pub trait GamePayload: Serialize + DeserializeOwned + Clone + Send + Sync + 'static {}
impl<Payload> GamePayload for Payload where
    Payload: Serialize + DeserializeOwned + Clone + Send + Sync + 'static
{
}

#[cfg(test)]
mod tests {
    use super::GamePayload;

    #[test]
    fn test_usage() {
        fn assert_game_payload<Payload: GamePayload>() {}
        assert_game_payload::<u8>();
    }
}

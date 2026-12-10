use vocabulary;

#[must_use]
pub fn peek_game() -> vocabulary::GameId {
    vocabulary::GameId::from("game")
}

#[cfg(test)]
mod tests {
    use vocabulary;

    use super::peek_game;

    #[test]
    fn test_usage() {
        assert_eq!(peek_game(), vocabulary::GameId::from("game"));
    }
}

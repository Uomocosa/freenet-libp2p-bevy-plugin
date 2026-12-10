fn main() {
    println!(
        "{}",
        leyline_vocabulary::GameId::generate_new_random_game_id()
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_usage() {
        let token = leyline_vocabulary::GameId::generate_new_random_game_id();
        assert_eq!(token.len(), 16);
        assert!(token.chars().all(|c| c.is_ascii_hexdigit()));
    }
}

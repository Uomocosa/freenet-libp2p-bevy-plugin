#[macro_export]
macro_rules! game_id {
    () => {
        $crate::GameId(format!(
            "{}/{}",
            env!("CARGO_PKG_NAME"),
            env!("CARGO_PKG_REPOSITORY"),
        ))
    };
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_usage() {
        let id = game_id!();
        assert!(id.as_str().contains("vocabulary"));
    }
}

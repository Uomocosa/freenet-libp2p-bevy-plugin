use std::path::PathBuf;

pub fn binary_from_env() -> PathBuf {
    std::env::var_os("E2E_FREENET_BINARY")
        .filter(|raw| !raw.is_empty())
        .map_or_else(|| PathBuf::from("freenet"), PathBuf::from)
}

// no test_usage necessary

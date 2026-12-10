use crate::testing;

const SUBSCRIBER_ALREADY_SET: &str = "a global default trace dispatcher has already been set";

pub fn init_test_logging() -> Result<(), String> {
    let filter = std::env::var("RUST_LOG")
        .unwrap_or_else(|_| testing::harness::DEFAULT_TEST_LOG_FILTER.to_string());
    let filter = tracing_subscriber::EnvFilter::try_new(filter)
        .map_err(|error| format!("test log filter: {error}"))?;
    match tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_test_writer()
        .try_init()
    {
        Ok(()) => Ok(()),
        Err(error) if error.to_string() == SUBSCRIBER_ALREADY_SET => Ok(()),
        Err(error) => Err(format!("test tracing subscriber: {error}")),
    }
}

#[cfg(test)]
mod tests {
    use super::init_test_logging;

    #[test]
    fn test_usage() {
        assert!(init_test_logging().is_ok());
        let second = init_test_logging();
        assert!(second.is_ok(), "second init: {second:?}");
    }
}

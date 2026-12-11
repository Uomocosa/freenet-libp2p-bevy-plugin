use crate::Client;

#[must_use]
pub fn disconnected_client() -> Client {
    let (write, _write_rx) = tokio::sync::mpsc::unbounded_channel();
    let (read_tx, read) = tokio::sync::mpsc::unbounded_channel();
    drop(read_tx);
    Client { write, read }
}

#[cfg(test)]
mod tests {
    use super::disconnected_client;

    #[tokio::test]
    async fn test_usage() {
        assert!(disconnected_client().recv().await.is_err());
    }
}

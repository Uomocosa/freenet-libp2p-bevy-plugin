use crate::{ClientError, RequestKind};

pub async fn run_with_timeout<T>(
    kind: RequestKind,
    request: impl std::future::Future<Output = Result<T, ClientError>>,
) -> Result<T, ClientError> {
    tokio::time::timeout(kind.timeout(), request)
        .await
        .unwrap_or(Err(ClientError::Timeout(kind)))
}

#[cfg(test)]
mod tests {
    use super::run_with_timeout;
    use crate::{ClientError, RequestKind};

    #[tokio::test]
    async fn test_usage() {
        let value =
            run_with_timeout(RequestKind::QueryPeers, async { Ok::<u8, ClientError>(7) }).await;
        assert_eq!(value.ok(), Some(7));
    }
}

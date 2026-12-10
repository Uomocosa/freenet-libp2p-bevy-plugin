use thiserror::Error;

#[derive(Debug, Error)]
pub enum TestNetError {
    #[error("local freenet gateway process failed")]
    Io(#[from] std::io::Error),
    #[error("repository root not found above the crate manifest")]
    RepoRootMissing,
    #[error("local freenet gateway did not answer within the deadline")]
    GatewayNotReady,
}

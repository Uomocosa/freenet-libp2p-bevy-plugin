use thiserror::Error;

use leyline_freenet as freenet_node;

#[derive(Debug, Error)]
pub enum LobbySetupError {
    #[error("lobby setup: embedded helper node failed to start")]
    NodeStart(#[source] freenet_node::NodeError),
    #[error("lobby setup: contract deploy failed")]
    Deploy(#[source] leyline_freenet::ClientError),
    #[error("lobby setup: contract not readable after deploy")]
    NotReadableAfterDeploy(#[source] leyline_freenet::ClientError),
}

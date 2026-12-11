use freenet_stdlib::client_api::{
    ClientRequest, HostResponse, NodeDiagnosticsConfig, NodeQuery, QueryResponse,
};

use crate::{Client, ClientError, NodeStatus, RequestKind};

pub async fn node_status(state: &mut Client) -> Result<NodeStatus, ClientError> {
    state.send(&ClientRequest::NodeQueries(NodeQuery::NodeDiagnostics {
        config: NodeDiagnosticsConfig::basic_status(),
    }))?;
    let reply = state.recv_reply(RequestKind::QueryNodeStatus).await?;
    let HostResponse::QueryResponse(QueryResponse::NodeDiagnostics(diagnostics)) = reply else {
        return Err(ClientError::UnexpectedResponse(format!("{reply:?}")));
    };
    let peers = state.connected_peers().await?;
    Ok(NodeStatus::from_diagnostics(&diagnostics, peers.len()))
}

#[cfg(test)]
mod tests {
    use freenet_stdlib::client_api::{ContractResponse, HostResponse};

    use crate::Client;
    use crate::testing;

    use super::node_status;

    #[tokio::test]
    async fn test_usage() {
        let (write, _write_rx) = tokio::sync::mpsc::unbounded_channel();
        let (read_tx, read) = tokio::sync::mpsc::unbounded_channel();
        drop(read_tx);
        let mut client = Client { write, read };
        assert!(node_status(&mut client).await.is_err());
    }

    #[tokio::test]
    async fn late_subscribe_response_does_not_break_node_status() {
        let key = testing::contract_key();
        let (write, _write_rx) = tokio::sync::mpsc::unbounded_channel();
        let (read_tx, read) = tokio::sync::mpsc::unbounded_channel();
        read_tx
            .send(Ok(HostResponse::ContractResponse(
                ContractResponse::SubscribeResponse {
                    key,
                    subscribed: true,
                },
            )))
            .ok();
        read_tx
            .send(Ok(testing::reachable_diagnostics_response()))
            .ok();
        read_tx
            .send(Ok(testing::no_connected_peers_response()))
            .ok();
        let mut client = Client { write, read };
        assert!(node_status(&mut client).await.is_ok());
    }

    #[tokio::test]
    async fn late_fetch_reply_does_not_break_node_status() {
        let key = testing::contract_key();
        let state = testing::TestState(9);
        let (write, _write_rx) = tokio::sync::mpsc::unbounded_channel();
        let (read_tx, read) = tokio::sync::mpsc::unbounded_channel();
        read_tx
            .send(Ok(testing::contract_get_response(key, &state)))
            .ok();
        read_tx
            .send(Ok(testing::contract_not_found_response(key)))
            .ok();
        read_tx
            .send(Ok(testing::reachable_diagnostics_response()))
            .ok();
        read_tx
            .send(Ok(testing::no_connected_peers_response()))
            .ok();
        let mut client = Client { write, read };
        assert!(node_status(&mut client).await.is_ok());
    }
}

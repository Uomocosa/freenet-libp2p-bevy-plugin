use freenet_stdlib::client_api::{ClientRequest, HostResponse, NodeQuery, QueryResponse};

use crate::{Client, ClientError, FreenetPeer, FreenetPeerId, RequestKind};

pub async fn connected_peers(state: &mut Client) -> Result<Vec<FreenetPeer>, ClientError> {
    state.send(&ClientRequest::NodeQueries(NodeQuery::ConnectedPeers))?;
    let reply = state.recv_reply(RequestKind::QueryPeers).await?;
    match reply {
        HostResponse::QueryResponse(QueryResponse::ConnectedPeers { peers }) => Ok(peers
            .into_iter()
            .map(|(peer, addr)| FreenetPeer {
                id: FreenetPeerId::from(peer.as_str()),
                addr,
            })
            .collect()),
        other => Err(ClientError::UnexpectedResponse(format!("{other:?}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::connected_peers;
    use crate::Client;

    #[tokio::test]
    async fn test_usage() {
        let (write, _write_rx) = tokio::sync::mpsc::unbounded_channel();
        let (read_tx, read) = tokio::sync::mpsc::unbounded_channel();
        drop(read_tx);
        let mut client = Client { write, read };
        assert!(connected_peers(&mut client).await.is_err());
    }
}

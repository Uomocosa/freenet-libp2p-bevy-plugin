use std::sync::Arc;

use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::Mutex;
use tokio::task::JoinHandle;

use crate::discovery;

pub struct BrpPeerServer {
    pub port: u16,
    pub delivered: Arc<Mutex<Vec<discovery::Lobby>>>,
    task: JoinHandle<()>,
}

impl BrpPeerServer {
    pub async fn start(outbox_result: Value) -> Result<Self, String> {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .map_err(|error| format!("brp peer bind: {error}"))?;
        let port = listener
            .local_addr()
            .map_err(|error| format!("brp peer addr: {error}"))?
            .port();
        let delivered = Arc::new(Mutex::new(Vec::new()));
        let for_task = Arc::clone(&delivered);
        let task = tokio::spawn(async move {
            loop {
                let Ok((mut stream, _)) = listener.accept().await else {
                    break;
                };
                let mut buffer = Vec::new();
                let mut chunk = [0u8; 4096];
                let header_end = loop {
                    let Ok(count) = stream.read(&mut chunk).await else {
                        break None;
                    };
                    if count == 0 {
                        break None;
                    }
                    let Some(bytes) = chunk.get(..count) else {
                        break None;
                    };
                    buffer.extend_from_slice(bytes);
                    if let Some(at) = buffer.windows(4).position(|part| part == b"\r\n\r\n") {
                        break Some(at.saturating_add(4));
                    }
                };
                let Some(header_end) = header_end else {
                    continue;
                };
                let Some(header_bytes) = buffer.get(..header_end) else {
                    continue;
                };
                let headers = String::from_utf8_lossy(header_bytes);
                let Some(content_length) = headers.lines().find_map(|line| {
                    line.to_ascii_lowercase()
                        .strip_prefix("content-length:")
                        .and_then(|value| value.trim().parse::<usize>().ok())
                }) else {
                    continue;
                };
                let body_end = header_end.saturating_add(content_length);
                while buffer.len() < body_end {
                    let Ok(count) = stream.read(&mut chunk).await else {
                        break;
                    };
                    if count == 0 {
                        break;
                    }
                    let Some(bytes) = chunk.get(..count) else {
                        break;
                    };
                    buffer.extend_from_slice(bytes);
                }
                let Some(body) = buffer.get(header_end..body_end) else {
                    continue;
                };
                let Ok(request) = serde_json::from_slice::<Value>(body) else {
                    continue;
                };
                let method = request
                    .get("method")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let result = if method == "freenet/outbox" {
                    outbox_result.clone()
                } else {
                    if let Some(lobby) = request
                        .get("params")
                        .and_then(|params| params.get("lobby"))
                        .cloned()
                        && let Ok(lobby) = serde_json::from_value::<discovery::Lobby>(lobby)
                    {
                        for_task.lock().await.push(lobby);
                    }
                    json!({ "delivered_lobby": true, "delivered_peers": 0 })
                };
                let response_body =
                    json!({ "jsonrpc": "2.0", "id": 1, "result": result }).to_string();
                let response = format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{response_body}",
                    response_body.len()
                );
                let _ = stream.write_all(response.as_bytes()).await;
            }
        });
        Ok(Self {
            port,
            delivered,
            task,
        })
    }
}

impl Drop for BrpPeerServer {
    #[rustfmt::skip]
    fn drop(&mut self) { self.task.abort(); }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::testing;

    #[tokio::test]
    async fn test_usage() {
        let server = testing::BrpPeerServer::start(json!([]))
            .await
            .expect("start peer");
        let client = leyline_e2e_orchestrator::testing::harness::BrpClient::new(server.port);
        let outbox: Vec<serde_json::Value> = client
            .call("freenet/outbox", serde_json::Value::Null)
            .await
            .expect("outbox answered");
        assert_eq!(outbox, Vec::<serde_json::Value>::new());
        let delivered: serde_json::Value = client
            .call("freenet/deliver", json!({ "lobby": {} }))
            .await
            .expect("deliver answered");
        assert_eq!(delivered["delivered_lobby"], true);
        assert_eq!(server.delivered.lock().await.len(), 1);
    }
}

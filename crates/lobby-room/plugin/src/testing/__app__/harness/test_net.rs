use std::path::{Path, PathBuf};
use std::time::Duration;

use atomic_delegate_macros::atomic_delegates;

use crate::testing;

pub struct TestNet {
    pub(crate) child: std::process::Child,
    pub ws_port: u16,
    pub network_port: u16,
    pub public_key_hex: String,
}

#[atomic_delegates]
impl TestNet {
    pub fn start() -> Result<Self, testing::harness::TestNetError> {}
}

impl Drop for TestNet {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[rustfmt::skip]
impl TestNet {
    #[must_use]
    pub fn gateway_address(&self) -> String { format!("127.0.0.1:{}", self.network_port) }
    #[must_use]
    pub fn gateway_entry(&self) -> String { format!("{},{}", self.gateway_address(), self.public_key_hex) }
    #[must_use]
    pub fn gateway_pid(&self) -> u32 { self.child.id() }
}

#[atomic_delegates]
impl TestNet {
    pub async fn wait_for_gateway_response(
        &self,
        budget: Duration,
    ) -> Result<(), testing::harness::TestNetError> {
    }
}

#[atomic_delegates]
impl TestNet {
    #[must_use]
    pub(crate) fn binary_from_env() -> PathBuf {}
    pub(crate) fn to_hex(bytes: &[u8]) -> String {}
}

impl TestNet {
    pub(crate) fn repo_root() -> Result<PathBuf, testing::harness::TestNetError> {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        manifest
            .ancestors()
            .find(|dir| dir.join(".git").exists())
            .map(Path::to_path_buf)
            .ok_or(testing::harness::TestNetError::RepoRootMissing)
    }
}

#[cfg(test)]
mod tests {
    use std::process::Command;
    use std::time::{Duration, Instant};

    use leyline_freenet as freenet_node;

    use super::TestNet;

    #[test]
    fn test_usage() {
        assert!(!TestNet::binary_from_env().as_os_str().is_empty());
        assert_eq!(TestNet::to_hex(&[171, 0, 255]), "ab00ff");
        assert!(TestNet::repo_root().is_ok());
    }

    #[tokio::test]
    #[ignore = "local freenet gateway: just tp lobby-room-plugin testnet_smoke --run-ignored only"]
    async fn testnet_smoke_starts_and_answers() {
        let started = Instant::now();
        let net = TestNet::start().expect("gateway starts");
        let spawned_in = started.elapsed();
        let ready = Instant::now();
        net.wait_for_gateway_response(Duration::from_secs(60))
            .await
            .expect("gateway answers our pinned client");
        let answered_in = ready.elapsed();
        let entry = net.gateway_entry();
        let (_, hex_key) = entry.rsplit_once(',').expect("gateway entry has a key");
        assert!(entry.starts_with("127.0.0.1:"), "{entry}");
        assert_eq!(hex_key.len(), 64);
        assert!(hex_key.bytes().all(|byte| byte.is_ascii_hexdigit()));
        let gateway: freenet_node::Gateway = entry.parse().expect("gateway entry parses");
        let node = freenet_node::EmbeddedNode::try_from_node_dir_and_gateway(None, Some(gateway))
            .await
            .expect("embedded node starts");
        let connected = Instant::now();
        let budget = Duration::from_secs(60);
        let mut node_peers = Vec::new();
        let mut gateway_peers = Vec::new();
        while (node_peers.is_empty() || gateway_peers.is_empty()) && connected.elapsed() < budget {
            if node_peers.is_empty()
                && let Ok(mut client) = leyline_freenet::Client::try_from_host_and_port(
                    "127.0.0.1",
                    node.websocket_port,
                )
                .await
            {
                node_peers = client.connected_peers().await.unwrap_or_default();
            }
            if gateway_peers.is_empty()
                && let Ok(mut client) =
                    leyline_freenet::Client::try_from_host_and_port("127.0.0.1", net.ws_port).await
            {
                gateway_peers = client.connected_peers().await.unwrap_or_default();
            }
            if node_peers.is_empty() || gateway_peers.is_empty() {
                tokio::time::sleep(Duration::from_millis(500)).await;
            }
        }
        assert!(
            !node_peers.is_empty(),
            "embedded node saw no connected peer within 60 s"
        );
        assert!(
            !gateway_peers.is_empty(),
            "gateway saw no connected peer within 60 s"
        );
        eprintln!(
            "testnet smoke: embedded node connected_in={:.2}s node_peers={} gateway_peers={}",
            connected.elapsed().as_secs_f64(),
            node_peers.len(),
            gateway_peers.len()
        );
        let status = std::fs::read_to_string(format!("/proc/{}/status", net.gateway_pid()))
            .unwrap_or_default();
        let rss = status
            .lines()
            .find(|line| line.starts_with("VmRSS:"))
            .unwrap_or("VmRSS: unavailable")
            .to_string();
        eprintln!(
            "testnet smoke: spawn={:.2}s first_response={:.2}s total={:.2}s {} ws_port={} network={} key={}",
            spawned_in.as_secs_f64(),
            answered_in.as_secs_f64(),
            started.elapsed().as_secs_f64(),
            rss,
            net.ws_port,
            net.gateway_address(),
            hex_key
        );
        drop(net);
        let leftover = Command::new("pgrep")
            .args(["-fa", "[f]reenet network --data-dir"])
            .output()
            .expect("pgrep runs");
        let leftover = String::from_utf8_lossy(&leftover.stdout);
        assert!(
            leftover.trim().is_empty(),
            "gateway survived drop: {leftover}"
        );
    }
}

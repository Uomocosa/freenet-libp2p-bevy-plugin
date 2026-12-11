use std::net::{IpAddr, Ipv4Addr, UdpSocket};
use std::path::PathBuf;

use atomic_delegate_macros::atomic_delegates;

use crate::{Gateway, NodeDir, NodeError};

#[derive(Debug)]
pub struct EmbeddedNode {
    pub node_dir: NodeDir,
    pub websocket_port: u16,
}

#[atomic_delegates]
impl EmbeddedNode {
    pub async fn try_from_node_dir_and_gateway(
        kept_node_dir: Option<PathBuf>,
        gateway: Option<Gateway>,
    ) -> Result<Self, NodeError> {
    }
}

impl EmbeddedNode {
    pub(crate) fn free_udp_port() -> Result<u16, NodeError> {
        let socket =
            UdpSocket::bind((IpAddr::V4(Ipv4Addr::LOCALHOST), 0)).map_err(NodeError::Bind)?;
        let address = socket.local_addr().map_err(NodeError::Bind)?;
        Ok(address.port())
    }
}

#[cfg(test)]
mod tests {
    use crate::EmbeddedNode;

    #[test]
    fn test_usage() {
        let port = EmbeddedNode::free_udp_port().expect("port");
        assert!(port > 0);
        let _ = EmbeddedNode::try_from_node_dir_and_gateway;
    }
}

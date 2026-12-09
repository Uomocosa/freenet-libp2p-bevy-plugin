use std::time::{Duration, Instant};

use crate::freenet;
use crate::testing;

pub async fn wait_for_gateway_response(
    net: &testing::harness::TestNet,
    budget: Duration,
) -> Result<(), testing::harness::TestNetError> {
    let started = Instant::now();
    loop {
        match freenet::Client::try_from_host_and_port("127.0.0.1", net.ws_port).await {
            Ok(mut client) => match client.connected_peers().await {
                Ok(_) => {
                    eprintln!(
                        "testnet: gateway answered_in={:.2}s",
                        started.elapsed().as_secs_f64()
                    );
                    return Ok(());
                }
                Err(error) => tracing::warn!(target: "testnet", ?error, "connected_peers failed"),
            },
            Err(error) => tracing::warn!(target: "testnet", ?error, "websocket connect failed"),
        }
        if started.elapsed() >= budget {
            return Err(testing::harness::TestNetError::GatewayNotReady);
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}

// no test_usage necessary

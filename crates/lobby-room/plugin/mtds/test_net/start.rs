use std::net::TcpListener;
use std::process::Command;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use rand_core::RngCore;
use x25519_dalek::{PublicKey, StaticSecret};

use crate::testing;

pub fn start() -> Result<testing::harness::TestNet, testing::harness::TestNetError> {
    let started = Instant::now();
    let binary = testing::harness::TestNet::binary_from_env();
    match Command::new(&binary).arg("--version").output() {
        Ok(output) => {
            let version = String::from_utf8_lossy(&output.stdout);
            tracing::info!(target: "testnet", version = %version.trim(), "testnet freenet version");
        }
        Err(error) => {
            tracing::warn!(target: "testnet", error = %error, "testnet freenet version check failed");
        }
    }
    let root = testing::harness::TestNet::repo_root()?;
    let stamp = format!(
        "{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    );
    let data_dir = root.join(".local-run").join("testnet").join(stamp);
    let log_dir = data_dir.join("logs");
    let xdg_config = data_dir.join("xdg-config");
    let xdg_data = data_dir.join("xdg-data");
    std::fs::create_dir_all(&xdg_config)?;
    std::fs::create_dir_all(&xdg_data)?;

    let mut secret_bytes = [0u8; 32];
    let mut rng = rand_core::OsRng;
    rng.fill_bytes(&mut secret_bytes);
    let public_key_hex = testing::harness::TestNet::to_hex(
        PublicKey::from(&StaticSecret::from(secret_bytes)).as_bytes(),
    );
    std::fs::write(
        data_dir.join("keypair.pem"),
        testing::harness::TestNet::to_hex(&secret_bytes),
    )?;

    let ws_listener = TcpListener::bind("127.0.0.1:0")?;
    let network_listener = TcpListener::bind("127.0.0.1:0")?;
    let ws_port = ws_listener.local_addr()?.port();
    let network_port = network_listener.local_addr()?.port();
    drop(ws_listener);
    drop(network_listener);

    let log = std::fs::File::create(data_dir.join("gateway.log"))?;
    let stderr = log.try_clone()?;
    let args = vec![
        "network".to_string(),
        "--data-dir".to_string(),
        data_dir.to_string_lossy().into_owned(),
        "--config-dir".to_string(),
        data_dir.to_string_lossy().into_owned(),
        "--ws-api-port".to_string(),
        ws_port.to_string(),
        "--network-address".to_string(),
        "127.0.0.1".to_string(),
        "--network-port".to_string(),
        network_port.to_string(),
        "--public-network-address".to_string(),
        "127.0.0.1".to_string(),
        "--public-network-port".to_string(),
        network_port.to_string(),
        "--skip-load-from-network".to_string(),
        "--is-gateway".to_string(),
        "--disable-auto-update".to_string(),
        "--transport-keypair".to_string(),
        data_dir.join("keypair.pem").to_string_lossy().into_owned(),
        "--log-dir".to_string(),
        log_dir.to_string_lossy().into_owned(),
    ];
    let child = Command::new(binary)
        .args(&args)
        .env("HOME", &data_dir)
        .env("XDG_CONFIG_HOME", &xdg_config)
        .env("XDG_DATA_HOME", &xdg_data)
        .env("FREENET_TELEMETRY_ENABLED", "false")
        .stdout(std::process::Stdio::from(log))
        .stderr(std::process::Stdio::from(stderr))
        .spawn()?;
    tracing::info!(
        target: "testnet",
        ms = started.elapsed().as_millis(),
        pid = child.id(),
        ws_port,
        network_port,
        public_key = %public_key_hex,
        dir = %data_dir.display(),
        log_dir = %log_dir.display(),
        "testnet gateway spawned"
    );
    Ok(testing::harness::TestNet {
        child,
        ws_port,
        network_port,
        public_key_hex,
    })
}

// no test_usage necessary

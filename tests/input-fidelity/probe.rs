use std::path::Path;
use std::time::Duration;

use input_fidelity_e2e::input_record::InputRecord;
use input_fidelity_e2e::window_geometry::WindowGeometry;
use leyline_e2e_orchestrator::testing::harness::{AppProcess, Polling};
use serde::de::DeserializeOwned;
use serde_json::Value;

pub struct ProbeApp {
    peer: AppProcess,
}

impl ProbeApp {
    /// # Errors
    /// Returns an error if the probe binary does not start or does not answer over BRP.
    pub async fn try_from_launch(bin: &Path, display: &str) -> Result<Self, String> {
        let args: [String; 0] = [];
        let peer = AppProcess::try_from_launch(bin, &args, Some(display))
            .await
            .map_err(|error| format!("probe launch: {error}"))?;
        Ok(Self { peer })
    }

    /// # Errors
    /// Returns an error if the probe app does not answer or the call times out.
    pub async fn call<T: DeserializeOwned>(
        &self,
        method: &str,
        params: Value,
    ) -> Result<T, String> {
        self.peer
            .call(method, params)
            .await
            .map_err(|error| self.peer.explain(&error))
    }

    /// # Errors
    /// Returns an error if the probe never reports enough frames in time.
    pub async fn wait_ready(&self) -> Result<(), String> {
        Polling::from(Duration::from_secs(30))
            .until(
                "probe ready",
                async || self.call::<bool>("probe/ready", Value::Null).await,
                |ready| *ready,
            )
            .await
            .map(|_| ())
    }

    /// # Errors
    /// Returns an error if the probe does not answer.
    pub async fn clear(&self) -> Result<(), String> {
        self.call::<Value>("probe/clear", Value::Null)
            .await
            .map(|_| ())
    }

    /// Waits until winit has seen the probe window's `FocusIn`; before that it
    /// drops every key event, so the real driver must not type yet.
    ///
    /// # Errors
    /// Returns an error if the probe never records a focus gain in time.
    pub async fn wait_for_focus(&self) -> Result<(), String> {
        Polling::from(Duration::from_secs(10))
            .until(
                "probe window focus",
                async || self.records().await,
                |records| {
                    records.iter().any(|record| {
                        matches!(record, InputRecord::FocusChanged { is_focused: true })
                    })
                },
            )
            .await
            .map(|_| ())
    }

    /// # Errors
    /// Returns an error if the probe does not answer.
    pub async fn records(&self) -> Result<Vec<InputRecord>, String> {
        self.call("probe/records", Value::Null).await
    }

    /// # Errors
    /// Returns an error if the probe does not answer.
    pub async fn window(&self) -> Result<WindowGeometry, String> {
        self.call("probe/window", Value::Null).await
    }

    /// # Errors
    /// Returns an error if the probe does not exit cleanly.
    pub async fn exit(mut self) -> Result<(), String> {
        self.peer.exit().await
    }
}

use std::process::Stdio;
use std::sync::Arc;

use tokio::process::Child;
use tokio::sync::Mutex;

use crate::domain::clock_config::{ClockColor, ClockConfig};

/// Owns the clock subprocess and applies config changes atomically.
///
/// Wrap in `Arc` and share across the HTTP handler and NATS subscriber.
pub struct ClockManager {
    config: Mutex<ClockConfig>,
    process: Mutex<Option<Child>>,
    matrix_root: String,
}

impl ClockManager {
    pub fn new(matrix_root: String) -> Arc<Self> {
        Arc::new(ClockManager {
            config: Mutex::new(ClockConfig::default()),
            process: Mutex::new(None),
            matrix_root,
        })
    }

    pub async fn get_config(&self) -> ClockConfig {
        self.config.lock().await.clone()
    }

    /// Replace color; restarts the process if currently enabled.
    pub async fn set_color(&self, color: ClockColor) {
        let new_cfg = {
            let mut cfg = self.config.lock().await;
            cfg.color = color;
            cfg.clone()
        };
        self.restart(new_cfg).await;
    }

    /// Enable or disable; kills or starts the process accordingly.
    pub async fn set_enabled(&self, enabled: bool) {
        let new_cfg = {
            let mut cfg = self.config.lock().await;
            cfg.enabled = enabled;
            cfg.clone()
        };
        self.restart(new_cfg).await;
    }

    /// Apply an arbitrary config snapshot.
    pub async fn apply(&self, new_config: ClockConfig) {
        *self.config.lock().await = new_config.clone();
        self.restart(new_config).await;
    }

    // ── internal ──────────────────────────────────────────────────────────────

    async fn restart(&self, config: ClockConfig) {
        let mut proc = self.process.lock().await;

        // Kill existing process if any
        if let Some(mut child) = proc.take() {
            let _ = child.kill().await;
        }

        if !config.enabled {
            return;
        }

        let bin = format!("{}/examples-api-use/clock", self.matrix_root);
        let font = format!("{}/fonts/texgyre-27.bdf", self.matrix_root);
        let color_arg = config.color.to_cli_arg();

        match tokio::process::Command::new("sudo")
            .args([
                bin.as_str(),
                "-f",
                font.as_str(),
                "--led-rows",
                "64",
                "--led-cols",
                "64",
                "-C",
                color_arg.as_str(),
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(child) => {
                *proc = Some(child);
            }
            Err(e) => {
                eprintln!("[clock_manager] failed to spawn: {e}");
            }
        }
    }
}

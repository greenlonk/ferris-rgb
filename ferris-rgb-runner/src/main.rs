use std::env;

use ferris_rgb_core::application::clock_manager::ClockManager;
use ferris_rgb_core::domain::clock_config::ClockConfig;
use ferris_rgb_core::infra::{http, nats_subscriber};

#[tokio::main]
async fn main() {
    let matrix_root = env::var("RPI_RGB_MATRIX_ROOT")
        .expect("RPI_RGB_MATRIX_ROOT must be set");

    let nats_url = env::var("NATS_URL")
        .unwrap_or_else(|_| "nats://localhost:4222".to_string());

    let manager = ClockManager::new(matrix_root);

    // Start clock with defaults on boot
    manager.apply(ClockConfig::default()).await;

    // NATS subscriber — runs in background, non-fatal if unavailable
    let m = manager.clone();
    tokio::spawn(async move {
        nats_subscriber::run_subscriber(nats_url, m).await;
    });

    // HTTP web panel — blocks until process exits
    http::run_server(manager).await;
}

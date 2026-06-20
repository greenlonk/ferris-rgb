use std::sync::Arc;

use futures::StreamExt;
use serde::Deserialize;

use crate::application::clock_manager::ClockManager;
use crate::domain::clock_config::ClockColor;

/// Commands accepted on the `ferris-rgb.command` subject.
///
/// Publish from anywhere on your cluster:
/// ```
/// nats pub ferris-rgb.command '{"type":"SetColor","r":255,"g":0,"b":0}'
/// nats pub ferris-rgb.command '{"type":"SetEnabled","enabled":false}'
/// ```
#[derive(Deserialize, Debug)]
#[serde(tag = "type")]
enum ClockCommand {
    SetColor { r: u8, g: u8, b: u8 },
    SetEnabled { enabled: bool },
}

/// Connect to NATS and drive the [`ClockManager`] from incoming messages.
///
/// Non-fatal: if NATS is unavailable the task logs a warning and exits,
/// leaving the HTTP panel fully functional.
pub async fn run_subscriber(nats_url: String, manager: Arc<ClockManager>) {
    let client = match async_nats::connect(&nats_url).await {
        Ok(c) => {
            println!("[nats] connected to {nats_url}");
            c
        }
        Err(e) => {
            eprintln!("[nats] could not connect to {nats_url}: {e} — running without NATS");
            return;
        }
    };

    let mut sub = match client.subscribe("ferris-rgb.command").await {
        Ok(s) => s,
        Err(e) => {
            eprintln!("[nats] subscribe failed: {e}");
            return;
        }
    };

    while let Some(msg) = sub.next().await {
        match serde_json::from_slice::<ClockCommand>(&msg.payload) {
            Ok(cmd) => {
                println!("[nats] received: {cmd:?}");
                match cmd {
                    ClockCommand::SetColor { r, g, b } => {
                        manager.set_color(ClockColor { r, g, b }).await;
                    }
                    ClockCommand::SetEnabled { enabled } => {
                        manager.set_enabled(enabled).await;
                    }
                }
            }
            Err(e) => {
                eprintln!("[nats] bad payload: {e}");
            }
        }
    }

    eprintln!("[nats] subscription ended");
}

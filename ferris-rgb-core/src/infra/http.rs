use std::sync::Arc;

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::{get, post},
};
use serde::{Deserialize, Serialize};

use crate::application::clock_manager::ClockManager;
use crate::domain::clock_config::ClockColor;

type Mgr = Arc<ClockManager>;

// ── request / response types ─────────────────────────────────────────────────

#[derive(Deserialize)]
struct SetColorRequest {
    /// CSS hex, e.g. "#0200ff"
    hex: String,
}

#[derive(Deserialize)]
struct SetEnabledRequest {
    enabled: bool,
}

#[derive(Serialize)]
struct ConfigResponse {
    color_hex: String,
    enabled: bool,
}

// ── server ───────────────────────────────────────────────────────────────────

pub async fn run_server(manager: Arc<ClockManager>) {
    let port = std::env::var("HTTP_PORT")
        .ok()
        .and_then(|v| v.parse::<u16>().ok())
        .unwrap_or(8888);

    let app = Router::new()
        .route("/", get(web_panel))
        .route("/api/config", get(api_get_config))
        .route("/api/color", post(api_set_color))
        .route("/api/enabled", post(api_set_enabled))
        .with_state(manager);

    let addr = format!("0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .unwrap_or_else(|e| panic!("failed to bind {addr}: {e}"));

    println!("[http] web panel → http://{addr}");
    axum::serve(listener, app).await.unwrap();
}

// ── handlers ─────────────────────────────────────────────────────────────────

async fn web_panel() -> Html<&'static str> {
    Html(PANEL_HTML)
}

async fn api_get_config(State(mgr): State<Mgr>) -> Json<ConfigResponse> {
    let cfg = mgr.get_config().await;
    Json(ConfigResponse {
        color_hex: cfg.color.to_hex(),
        enabled: cfg.enabled,
    })
}

async fn api_set_color(
    State(mgr): State<Mgr>,
    Json(req): Json<SetColorRequest>,
) -> impl IntoResponse {
    match ClockColor::from_hex(&req.hex) {
        Some(color) => {
            mgr.set_color(color).await;
            let cfg = mgr.get_config().await;
            (
                StatusCode::OK,
                Json(ConfigResponse {
                    color_hex: cfg.color.to_hex(),
                    enabled: cfg.enabled,
                }),
            )
                .into_response()
        }
        None => (StatusCode::BAD_REQUEST, "invalid hex color").into_response(),
    }
}

async fn api_set_enabled(
    State(mgr): State<Mgr>,
    Json(req): Json<SetEnabledRequest>,
) -> Json<ConfigResponse> {
    mgr.set_enabled(req.enabled).await;
    let cfg = mgr.get_config().await;
    Json(ConfigResponse {
        color_hex: cfg.color.to_hex(),
        enabled: cfg.enabled,
    })
}

// ── embedded web panel ────────────────────────────────────────────────────────

static PANEL_HTML: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>ferris-rgb</title>
  <style>
    *, *::before, *::after { box-sizing: border-box; margin: 0; padding: 0; }

    body {
      font-family: 'Inter', system-ui, sans-serif;
      background: #0e0e10;
      color: #e8e8e8;
      min-height: 100vh;
      display: flex;
      align-items: center;
      justify-content: center;
    }

    .panel {
      background: #18181c;
      border: 1px solid #2a2a30;
      border-radius: 16px;
      padding: 2rem;
      width: 320px;
      display: flex;
      flex-direction: column;
      gap: 1.5rem;
    }

    header {
      display: flex;
      align-items: center;
      gap: .6rem;
    }

    header h1 {
      font-size: 1.1rem;
      font-weight: 600;
      letter-spacing: -.01em;
    }

    .dot {
      width: 10px;
      height: 10px;
      border-radius: 50%;
      background: #3a3a40;
      transition: background .3s;
    }
    .dot.on  { background: #22c55e; box-shadow: 0 0 6px #22c55e88; }
    .dot.off { background: #ef4444; }

    .card {
      background: #111114;
      border: 1px solid #222228;
      border-radius: 10px;
      padding: 1rem 1.2rem;
      display: flex;
      flex-direction: column;
      gap: .75rem;
    }

    label {
      font-size: .75rem;
      font-weight: 500;
      text-transform: uppercase;
      letter-spacing: .06em;
      color: #888;
    }

    .color-row {
      display: flex;
      align-items: center;
      gap: .75rem;
    }

    input[type="color"] {
      -webkit-appearance: none;
      appearance: none;
      width: 44px;
      height: 44px;
      border: none;
      border-radius: 8px;
      cursor: pointer;
      padding: 2px;
      background: #2a2a30;
    }

    input[type="color"]::-webkit-color-swatch-wrapper { padding: 0; }
    input[type="color"]::-webkit-color-swatch { border: none; border-radius: 6px; }

    .hex-display {
      font-family: 'JetBrains Mono', monospace;
      font-size: .9rem;
      color: #aaa;
      flex: 1;
    }

    button {
      border: none;
      border-radius: 8px;
      font-size: .85rem;
      font-weight: 600;
      cursor: pointer;
      padding: .55rem 1rem;
      transition: opacity .15s, transform .1s;
    }

    button:active { transform: scale(.97); }
    button:disabled { opacity: .4; cursor: default; }

    .btn-apply {
      background: #3b82f6;
      color: #fff;
      width: 100%;
    }
    .btn-apply:hover:not(:disabled) { opacity: .85; }

    .btn-enable  { background: #22c55e; color: #fff; width: 100%; }
    .btn-disable { background: #ef4444; color: #fff; width: 100%; }
    .btn-enable:hover:not(:disabled),
    .btn-disable:hover:not(:disabled) { opacity: .85; }

    .status-text {
      font-size: .8rem;
      color: #666;
      text-align: center;
    }
  </style>
</head>
<body>
<div class="panel">
  <header>
    <span>&#x1F980;</span>
    <h1>ferris-rgb</h1>
    <div id="statusDot" class="dot" style="margin-left:auto"></div>
  </header>

  <div class="card">
    <label>Clock color</label>
    <div class="color-row">
      <input type="color" id="colorPicker" value="#0200ff">
      <span class="hex-display" id="hexDisplay">#0200ff</span>
    </div>
    <button class="btn-apply" id="applyBtn">Apply color</button>
  </div>

  <div class="card">
    <label>Clock power</label>
    <button id="toggleBtn">...</button>
    <p class="status-text" id="statusText">loading...</p>
  </div>
</div>

<script>
  const colorPicker = document.getElementById('colorPicker');
  const hexDisplay  = document.getElementById('hexDisplay');
  const applyBtn    = document.getElementById('applyBtn');
  const toggleBtn   = document.getElementById('toggleBtn');
  const statusDot   = document.getElementById('statusDot');
  const statusText  = document.getElementById('statusText');

  let currentEnabled = true;

  async function fetchConfig() {
    try {
      const r = await fetch('/api/config');
      const d = await r.json();
      applyState(d);
    } catch (e) {
      statusText.textContent = 'unreachable';
    }
  }

  function applyState({ color_hex, enabled }) {
    colorPicker.value = color_hex;
    hexDisplay.textContent = color_hex;
    currentEnabled = enabled;

    statusDot.className = 'dot ' + (enabled ? 'on' : 'off');
    statusText.textContent = enabled ? 'Clock is running' : 'Clock is off';
    toggleBtn.textContent  = enabled ? 'Disable clock' : 'Enable clock';
    toggleBtn.className    = enabled ? 'btn-disable' : 'btn-enable';
  }

  colorPicker.addEventListener('input', () => {
    hexDisplay.textContent = colorPicker.value;
  });

  applyBtn.addEventListener('click', async () => {
    applyBtn.disabled = true;
    try {
      const r = await fetch('/api/color', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ hex: colorPicker.value }),
      });
      applyState(await r.json());
    } finally {
      applyBtn.disabled = false;
    }
  });

  toggleBtn.addEventListener('click', async () => {
    toggleBtn.disabled = true;
    try {
      const r = await fetch('/api/enabled', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ enabled: !currentEnabled }),
      });
      applyState(await r.json());
    } finally {
      toggleBtn.disabled = false;
    }
  });

  fetchConfig();
</script>
</body>
</html>
"##;

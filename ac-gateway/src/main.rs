// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Emir Ataide

use axum::{
    extract::{Request, State, Path},
    response::{IntoResponse, Response},
    routing::post,
    Router,
    body::Body,
};
use clap::Parser;
use std::net::SocketAddr;
use tokio::net::TcpListener;
use tracing::{info, error};
use reqwest::Client;
use serde_json::Value;
use tower_http::trace::TraceLayer;
use serde::Serialize;

#[derive(Parser, Clone)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(short = 'H', long, default_value = "0.0.0.0")]
    host: String,

    #[arg(short = 'P', long, default_value_t = 3000)]
    port: u16,

    #[arg(long, default_value = "https://api.openai.com/v1")]
    upstream: String,
}

#[derive(Clone)]
struct AppState {
    client: Client,
    upstream_url: String,
}

#[derive(Serialize)]
struct IntentRequest {
    trace_id: String,
    intent: String,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();
    
    let args = Args::parse();

    let state = AppState {
        client: Client::new(),
        upstream_url: args.upstream.clone(),
    };

    let app = Router::new()
        // Session-aware route
        .route("/v1/session/:session_id/chat/completions", post(session_chat_completions_handler))
        // Standard route (fallback)
        .route("/v1/chat/completions", post(chat_completions_handler))
        // Catch-all
        .fallback(proxy_fallback)
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let addr: SocketAddr = format!("{}:{}", args.host, args.port).parse().unwrap();
    info!("🚀 Onefend Gateway listening on {}", addr);
    info!("🔗 Proxying to {}", args.upstream);

    let listener = TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn session_chat_completions_handler(
    State(state): State<AppState>,
    Path(session_id): Path<String>,
    req: Request,
) -> Response {
    process_proxy(state, req, true, Some(session_id)).await
}

async fn chat_completions_handler(
    State(state): State<AppState>,
    req: Request,
) -> Response {
    process_proxy(state, req, true, None).await
}

async fn proxy_fallback(
    State(state): State<AppState>,
    req: Request,
) -> Response {
    process_proxy(state, req, false, None).await
}

async fn process_proxy(state: AppState, req: Request, extract_intent: bool, session_id: Option<String>) -> Response {
    // 1. Capture parts of the request before consuming body
    let path_query = req.uri().path_and_query().map(|pq| pq.as_str().to_string()).unwrap_or_else(|| req.uri().path().to_string());
    let method = req.method().clone();
    let headers = req.headers().clone();

    // 2. Read Body
    let body_bytes = match axum::body::to_bytes(req.into_body(), usize::MAX).await {
        Ok(b) => b,
        Err(e) => return (axum::http::StatusCode::BAD_REQUEST, e.to_string()).into_response(),
    };

    // 3. Extract Intent
    if extract_intent {
        if let Ok(json_body) = serde_json::from_slice::<Value>(&body_bytes) {
            let intent_opt = extract_intent_text(&json_body);
            if let Some(intent) = intent_opt {
                info!("🧠 CAPTURED INTENT: \"{}\"", intent.replace("\n", " ").chars().take(80).collect::<String>());
                
                if let Some(sid) = &session_id {
                    let client = state.client.clone();
                    let sid_clone = sid.clone();
                    let intent_clone = intent.clone();
                    
                    // Send to Notary asynchronously
                    tokio::spawn(async move {
                        let req = IntentRequest {
                            trace_id: sid_clone,
                            intent: intent_clone,
                        };
                        match client.post("http://127.0.0.1:8000/intent").json(&req).send().await {
                            Ok(_) => info!("✅ Intent sent to Notary"),
                            Err(e) => error!("❌ Failed to send intent to Notary: {}", e),
                        }
                    });
                } else {
                    info!("⚠️ Request has no Session ID - Intent not linked.");
                }
            }
        }
    }

    // 4. Construct Upstream URL
    let upstream_base = state.upstream_url.trim_end_matches('/');
    
    // Logic to cleanup path
    // If session_id is present, the path looks like /v1/session/{sid}/chat/completions
    // We need to transform it to /chat/completions (assuming upstream already has /v1 implied or explicit)
    // Actually, usually user passes /chat/completions relative to base.
    
    // Simplest logic: If we matched the session route, we know the suffix is what we want.
    // The path contains everything.
    let mut clean_path = path_query.clone();
    
    if let Some(sid) = &session_id {
        // Remove /v1/session/{sid}
        let prefix = format!("/v1/session/{}", sid);
        clean_path = clean_path.replace(&prefix, "");
        // Also handling optional trailing slash issues if needed, but usually it's fine.
    }
    
    // Further cleanup: if upstream ends in /v1, and clean_path starts with /v1, remove one.
    // If upstream is "https://api.openai.com/v1" and clean_path is "/v1/chat/completions",
    // We want "https://api.openai.com/v1/chat/completions".
    // So strip leading /v1 from clean_path if it exists.
    
    if clean_path.starts_with("/v1") {
        clean_path = clean_path.replacen("/v1", "", 1);
    }
    
    // Ensure leading slash for safety in concat (though replace usually leaves one if not careful)
    if !clean_path.starts_with('/') {
        clean_path = format!("/{}", clean_path);
    }

    let target_url = format!("{}{}", upstream_base, clean_path);
    
    // info!("Proxying to: {}", target_url);

    let mut upstream_req = state.client.request(method, &target_url);

    for (key, value) in headers.iter() {
        if key.as_str() != "host" && key.as_str() != "content-length" {
            upstream_req = upstream_req.header(key, value);
        }
    }

    upstream_req = upstream_req.body(body_bytes);

    match upstream_req.send().await {
        Ok(upstream_res) => {
            let status = upstream_res.status();
            let headers = upstream_res.headers().clone();
            let stream = upstream_res.bytes_stream();
            let body = Body::from_stream(stream);

            let mut response = Response::new(body);
            *response.status_mut() = status;
            for (key, value) in headers.iter() {
                response.headers_mut().insert(key, value.clone());
            }
            response
        },
        Err(e) => {
            error!("Upstream connection error: {}", e);
            (axum::http::StatusCode::BAD_GATEWAY, e.to_string()).into_response()
        }
    }
}

fn extract_intent_text(json: &Value) -> Option<String> {
    if let Some(messages) = json.get("messages").and_then(|m| m.as_array()) {
        if let Some(user_msg) = messages.iter().rev().find(|m| 
            m.get("role").and_then(|r| r.as_str()) == Some("user")
        ) {
            return user_msg.get("content").and_then(|c| c.as_str()).map(|s| s.to_string());
        }
    }
    None
}

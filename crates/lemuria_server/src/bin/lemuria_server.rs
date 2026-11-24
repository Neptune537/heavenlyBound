//! Pure-Rust local development HTTP & authoritative WebSocket world server binary.

use lemuria_server::{build_router, ServerAppState};
use std::path::PathBuf;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bind_addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8765".into());
    let dist_dir = std::env::var("DIST_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../dist"));
    let state = ServerAppState::new(dist_dir.clone());
    let router = build_router(state);
    let listener = TcpListener::bind(&bind_addr).await?;
    println!("lemuria_server serving {} on http://{bind_addr} (WS /, /ws)", dist_dir.display());
    axum::serve(listener, router).await?;
    Ok(())
}

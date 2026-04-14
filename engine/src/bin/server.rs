//! Minimal HTTP server for health checks and future PolicyEngine APIs.

use std::net::SocketAddr;

use axum::{routing::get, Router};
use policyengine::config::Config;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let config = Config::default();
    let addr: SocketAddr = format!("{}:{}", config.network.http.host, config.network.http.port)
        .parse()?;

    let app = Router::new()
        .route("/health", get(|| async { "ok" }))
        .route(
            "/",
            get(|| async { "Security Envelopes policyengine-server" }),
        );

    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(?addr, "listening");
    axum::serve(listener, app).await?;
    Ok(())
}

mod catalog;
mod server;

use anyhow::Result;
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
};
use rmcp::{ServiceExt, transport::stdio};
use server::Shelf;
use std::env;
use tracing_subscriber::EnvFilter;

pub const PORT: u16 = 8792;

fn http_port() -> u16 {
    env::args()
        .position(|arg| arg == "--port")
        .and_then(|index| env::args().nth(index + 1))
        .and_then(|value| value.parse().ok())
        .unwrap_or(PORT)
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse()?))
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .init();

    if env::args().any(|arg| arg == "--http") {
        serve_http(http_port()).await
    } else {
        serve_stdio().await
    }
}

async fn serve_stdio() -> Result<()> {
    let service = Shelf::new().serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}

async fn serve_http(port: u16) -> Result<()> {
    let address = format!("127.0.0.1:{port}");
    let token = tokio_util::sync::CancellationToken::new();
    let service = StreamableHttpService::new(
        || Ok(Shelf::new()),
        LocalSessionManager::default().into(),
        StreamableHttpServerConfig::default().with_cancellation_token(token.child_token()),
    );
    let router = axum::Router::new().route_service("/mcp", service);
    let listener = tokio::net::TcpListener::bind(&address).await?;
    eprintln!("Tool Shelf router is on at http://{address}/mcp");
    axum::serve(listener, router)
        .with_graceful_shutdown(async move {
            let _ = tokio::signal::ctrl_c().await;
            token.cancel();
        })
        .await?;
    Ok(())
}

pub mod catalog;
pub mod install;
pub mod server;
pub mod skill;

use anyhow::Result;
use rmcp::transport::streamable_http_server::{
    session::local::LocalSessionManager, StreamableHttpServerConfig, StreamableHttpService,
};
use rmcp::{transport::stdio, ServiceExt};
use server::Shelf;
use shelf_core::Tool;
use std::sync::{Arc, Once};
use tracing_subscriber::EnvFilter;

pub const PORT: u16 = 8792;

fn init_tracing() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let _ = tracing_subscriber::fmt()
            .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse().unwrap()))
            .with_writer(std::io::stderr)
            .with_ansi(false)
            .try_init();
    });
}

fn http_port(args: &[String]) -> u16 {
    args.iter()
        .position(|arg| arg == "--port")
        .and_then(|index| args.get(index + 1))
        .and_then(|value| value.parse().ok())
        .unwrap_or(PORT)
}

pub async fn run(args: &[String]) -> Result<()> {
    init_tracing();
    if args.iter().any(|arg| arg == "--http") {
        serve_http(http_port(args)).await
    } else {
        serve_stdio().await
    }
}

pub fn run_blocking(args: &[String]) -> Result<()> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    runtime.block_on(run(args))
}

async fn serve_stdio() -> Result<()> {
    let service = Shelf::new().serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}

/// Every HTTP session answers from the one list this process loaded, so a
/// new session does not read or fetch the list again. A restart loads it anew.
fn session_factory(
    tools: Arc<Vec<Tool>>,
) -> impl Fn() -> std::io::Result<Shelf> + Send + Sync + 'static {
    move || Ok(Shelf::with_tools(tools.clone()))
}

async fn serve_http(port: u16) -> Result<()> {
    let address = format!("127.0.0.1:{port}");
    let token = tokio_util::sync::CancellationToken::new();
    let service = StreamableHttpService::new(
        session_factory(catalog::load_index()),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_http_session_shares_the_one_loaded_list() {
        let tools = Arc::new(shelf_core::bundled_tools());
        let factory = session_factory(tools.clone());
        let first = factory().expect("first session");
        let second = factory().expect("second session");
        assert!(Arc::ptr_eq(&first.tools, &tools));
        assert!(Arc::ptr_eq(&second.tools, &tools));
    }
}

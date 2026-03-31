//! IEC 104 Collector Service Entry Point

use anyhow::Result;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use iec104_collector::{Config, CollectorService};

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Starting IEC 104 Collector Service");

    // Load configuration
    let config = Config::from_env()
        .or_else(|_| Config::from_file("config/default.toml"))?;

    tracing::info!("Loaded configuration for node: {}", config.node_name);

    // Start collector service
    let service = CollectorService::new(&config).await?;
    service.run().await?;

    tracing::info!("Service stopped");
    Ok(())
}
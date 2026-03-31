//! TDengine Storage Implementation (Placeholder)

use chrono::Utc;
use serde::Deserialize;

use crate::protocol::types::{TelemetryPoint, TelesignallingPoint};

/// Storage configuration
#[derive(Debug, Clone, Deserialize)]
pub struct StorageConfig {
    pub dsn: String,
    pub db_5s: String,
    pub db_1m: String,
    pub db_10m: String,
    pub db_15m: String,
}

/// TDengine storage client (placeholder)
pub struct TaosStorage {
    config: StorageConfig,
}

impl TaosStorage {
    /// Create a new storage client
    pub async fn new(config: &StorageConfig) -> anyhow::Result<Self> {
        tracing::info!("Would connect to TDengine: {}", config.dsn);
        tracing::warn!("TDengine integration is disabled - taos client not configured");

        Ok(Self {
            config: config.clone(),
        })
    }

    /// Insert telemetry data
    pub async fn insert_telemetry(
        &self,
        channel_id: u32,
        points: &[TelemetryPoint],
        is_total_call: bool,
    ) -> anyhow::Result<()> {
        if points.is_empty() {
            return Ok(());
        }

        let table = if is_total_call {
            "telemetry_total"
        } else {
            "telemetry_spontaneous"
        };

        let sql = self.build_telemetry_insert_sql(channel_id, table, points);

        tracing::debug!(
            "Would insert {} telemetry points to {} (SQL: {} bytes)",
            points.len(),
            self.config.db_5s,
            sql.len()
        );

        Ok(())
    }

    /// Insert telesignalling data
    pub async fn insert_telesignalling(
        &self,
        channel_id: u32,
        points: &[TelesignallingPoint],
        is_total_call: bool,
    ) -> anyhow::Result<()> {
        if points.is_empty() {
            return Ok(());
        }

        let table = if is_total_call {
            "telesignalling_total"
        } else {
            "telesignalling_spontaneous"
        };

        let sql = self.build_telesignalling_insert_sql(channel_id, table, points);

        tracing::debug!(
            "Would insert {} signal points to {} (SQL: {} bytes)",
            points.len(),
            self.config.db_5s,
            sql.len()
        );

        Ok(())
    }

    /// Build telemetry insert SQL
    fn build_telemetry_insert_sql(
        &self,
        channel_id: u32,
        table: &str,
        points: &[TelemetryPoint],
    ) -> String {
        let values: Vec<String> = points
            .iter()
            .map(|p| {
                let ts = p.timestamp.unwrap_or_else(Utc::now).timestamp_millis();
                format!(
                    "({},{},{},{},{},{},{})",
                    ts,
                    channel_id,
                    p.address.0,
                    p.value,
                    p.quality.iv as i32,
                    p.quality.nt as i32,
                    p.quality.bl as i32
                )
            })
            .collect();

        format!("INSERT INTO {} VALUES {}", table, values.join(","))
    }

    /// Build telesignalling insert SQL
    fn build_telesignalling_insert_sql(
        &self,
        channel_id: u32,
        table: &str,
        points: &[TelesignallingPoint],
    ) -> String {
        let values: Vec<String> = points
            .iter()
            .map(|p| {
                let ts = p.timestamp.unwrap_or_else(Utc::now).timestamp_millis();
                format!(
                    "({},{},{},{},{},{},{},{})",
                    ts,
                    channel_id,
                    p.address.0,
                    p.state as i32,
                    p.quality.iv as i32,
                    p.quality.nt as i32,
                    p.quality.sb as i32,
                    p.quality.bl as i32
                )
            })
            .collect();

        format!("INSERT INTO {} VALUES {}", table, values.join(","))
    }
}
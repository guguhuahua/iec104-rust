//! Redis Client

use redis::aio::ConnectionManager;
use redis::AsyncCommands;

/// Redis client for state management
#[derive(Clone)]
pub struct RedisClient {
    conn: ConnectionManager,
}

impl RedisClient {
    /// Create a new Redis client
    pub async fn new(url: &str) -> anyhow::Result<Self> {
        let client = redis::Client::open(url)?;
        let conn = ConnectionManager::new(client).await?;

        tracing::info!("Redis client connected");

        Ok(Self { conn })
    }

    /// Publish data ready notification
    pub async fn publish_data_ready(
        &mut self,
        channel_id: u32,
        data_type: &str,
    ) -> anyhow::Result<()> {
        let key = format!("iec104:data:ready:{}:{}", channel_id, data_type);
        let timestamp = chrono::Utc::now().timestamp();

        let _: () = self.conn.publish(&key, timestamp).await?;

        tracing::trace!("Published data ready: {}", key);
        Ok(())
    }

    /// Set channel status
    pub async fn set_channel_status(
        &mut self,
        channel_id: u32,
        status: &str,
    ) -> anyhow::Result<()> {
        let key = format!("iec104:channel:status:{}", channel_id);
        let timestamp = chrono::Utc::now().to_rfc3339();

        let _: () = self.conn.set(&key, format!("{}:{}", status, timestamp)).await?;
        let _: () = self.conn.expire(&key, 300).await?; // 5 minutes TTL

        Ok(())
    }

    /// Get channel status
    pub async fn get_channel_status(&mut self, channel_id: u32) -> anyhow::Result<Option<String>> {
        let key = format!("iec104:channel:status:{}", channel_id);
        let status: Option<String> = self.conn.get(&key).await?;
        Ok(status)
    }
}
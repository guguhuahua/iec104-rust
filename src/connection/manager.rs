//! Connection Manager

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use serde::{Deserialize, Serialize};

use crate::protocol::session::{Iec104Session, SessionConfig};

/// Channel configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChannelConfig {
    pub id: u32,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub common_address: u16,
    pub enabled: bool,
}

impl ChannelConfig {
    pub fn new(id: u32, name: String, host: String, port: u16, common_address: u16) -> Self {
        Self {
            id,
            name,
            host,
            port,
            common_address,
            enabled: true,
        }
    }
}

/// Active connection
pub struct ActiveConnection {
    pub channel: ChannelConfig,
    pub session: Arc<Iec104Session>,
    pub task_handle: tokio::task::JoinHandle<()>,
}

/// Connection manager
pub struct ConnectionManager {
    /// All channel configurations
    channels: RwLock<HashMap<u32, ChannelConfig>>,

    /// Active connections
    connections: RwLock<HashMap<u32, ActiveConnection>>,

    /// Service node name
    node_name: String,
}

impl ConnectionManager {
    /// Create a new connection manager
    pub fn new(node_name: String) -> Self {
        Self {
            channels: RwLock::new(HashMap::new()),
            connections: RwLock::new(HashMap::new()),
            node_name,
        }
    }

    /// Add a channel configuration
    pub async fn add_channel(&self, config: ChannelConfig) {
        self.channels.write().await.insert(config.id, config);
    }

    /// Remove a channel configuration
    pub async fn remove_channel(&self, id: u32) {
        self.channels.write().await.remove(&id);
        if let Some(conn) = self.connections.write().await.remove(&id) {
            conn.task_handle.abort();
            tracing::info!("Channel {} connection stopped", id);
        }
    }

    /// Update a channel configuration
    pub async fn update_channel(&self, config: ChannelConfig) {
        self.remove_channel(config.id).await;
        self.add_channel(config).await;
    }

    /// Get a channel configuration
    pub async fn get_channel(&self, id: u32) -> Option<ChannelConfig> {
        self.channels.read().await.get(&id).cloned()
    }

    /// Get all channel configurations
    pub async fn get_all_channels(&self) -> Vec<ChannelConfig> {
        self.channels.read().await.values().cloned().collect()
    }

    /// Get active session count
    pub async fn active_count(&self) -> usize {
        self.connections.read().await.len()
    }

    /// Check if channel is connected
    pub async fn is_connected(&self, id: u32) -> bool {
        self.connections
            .read()
            .await
            .get(&id)
            .map(|c| c.session.is_connected())
            .unwrap_or(false)
    }

    /// Get node name
    pub fn node_name(&self) -> &str {
        &self.node_name
    }
}
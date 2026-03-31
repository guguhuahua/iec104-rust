//! Collector Service

use std::sync::Arc;
use tokio::signal;

use crate::config::Config;
use crate::connection::ConnectionManager;
use crate::messaging::{KafkaConfigConsumer, KafkaDataProducer, ChannelMessage, RedisClient};
use crate::protocol::types::{TelemetryMessage, TelesignallingMessage};
use crate::storage::TaosStorage;

/// Collected data from channels
#[derive(Debug, Clone)]
pub enum CollectedData {
    Telemetry {
        channel_id: u32,
        message: TelemetryMessage,
    },
    Telesignalling {
        channel_id: u32,
        message: TelesignallingMessage,
    },
}

/// Collector service
pub struct CollectorService {
    connection_manager: Arc<ConnectionManager>,
    storage: Arc<TaosStorage>,
    kafka_consumer: Option<KafkaConfigConsumer>,
    kafka_producer: Option<KafkaDataProducer>,
    redis: Option<RedisClient>,
}

impl CollectorService {
    /// Create a new collector service
    pub async fn new(config: &Config) -> anyhow::Result<Self> {
        // Initialize storage
        let storage = Arc::new(
            TaosStorage::new(&crate::storage::StorageConfig {
                dsn: config.taos.dsn.clone(),
                db_5s: config.taos.db_5s.clone(),
                db_1m: config.taos.db_1m.clone(),
                db_10m: config.taos.db_10m.clone(),
                db_15m: config.taos.db_15m.clone(),
            })
            .await?,
        );

        // Initialize connection manager
        let connection_manager = Arc::new(ConnectionManager::new(config.node_name.clone()));

        // Initialize Kafka consumer
        let kafka_consumer = if !config.kafka.brokers.is_empty() {
            Some(KafkaConfigConsumer::new(
                &config.kafka.brokers,
                &config.kafka.group_id,
                &config.kafka.config_topic,
            )?)
        } else {
            None
        };

        // Initialize Kafka producer
        let kafka_producer = if config.kafka.enable_data_forward && !config.kafka.brokers.is_empty()
        {
            Some(KafkaDataProducer::new(
                &config.kafka.brokers,
                &config.kafka.data_topic_prefix,
            )?)
        } else {
            None
        };

        // Initialize Redis client
        let redis = if !config.redis.url.is_empty() {
            Some(RedisClient::new(&config.redis.url).await?)
        } else {
            None
        };

        Ok(Self {
            connection_manager,
            storage,
            kafka_consumer,
            kafka_producer,
            redis,
        })
    }

    /// Run the collector service
    pub async fn run(self) -> anyhow::Result<()> {
        tracing::info!(
            "Starting IEC 104 collector service: {}",
            self.connection_manager.node_name()
        );

        // Create data channel
        let (data_tx, mut data_rx) = tokio::sync::mpsc::channel::<CollectedData>(1000);

        // Start config listener
        let manager = self.connection_manager.clone();
        let kafka = self.kafka_consumer;
        let config_handle = tokio::spawn(async move {
            if let Some(consumer) = kafka {
                tracing::info!("Starting config listener");
                while let Some(msg) = consumer.recv().await {
                    Self::handle_config_message(&manager, msg).await;
                }
            }
        });

        // Start data processor
        let storage = self.storage.clone();
        let kafka_producer = self.kafka_producer.clone();
        let redis = self.redis.clone();

        let data_handle = tokio::spawn(async move {
            tracing::info!("Starting data processor");
            while let Some(data) = data_rx.recv().await {
                Self::process_data(&storage, &kafka_producer, &redis, data).await;
            }
        });

        // Wait for shutdown signal
        signal::ctrl_c().await?;
        tracing::info!("Shutdown signal received");

        // Cleanup
        config_handle.abort();
        data_handle.abort();

        tracing::info!("Service stopped");
        Ok(())
    }

    /// Handle configuration message from Kafka
    async fn handle_config_message(manager: &Arc<ConnectionManager>, msg: ChannelMessage) {
        match msg {
            ChannelMessage::Add { channel } => {
                tracing::info!("Adding channel: {} ({})", channel.id, channel.name);
                manager.add_channel(channel).await;
            }
            ChannelMessage::Remove { channel_id } => {
                tracing::info!("Removing channel: {}", channel_id);
                manager.remove_channel(channel_id).await;
            }
            ChannelMessage::Start { channel_id } => {
                tracing::info!("Starting channel: {}", channel_id);
                // TODO: Start channel connection
            }
            ChannelMessage::Stop { channel_id } => {
                tracing::info!("Stopping channel: {}", channel_id);
                manager.remove_channel(channel_id).await;
            }
            ChannelMessage::Update { channel } => {
                tracing::info!("Updating channel: {}", channel.id);
                manager.update_channel(channel).await;
            }
        }
    }

    /// Process collected data
    async fn process_data(
        storage: &Arc<TaosStorage>,
        kafka_producer: &Option<KafkaDataProducer>,
        redis: &Option<RedisClient>,
        data: CollectedData,
    ) {
        match &data {
            CollectedData::Telemetry {
                channel_id,
                message,
            } => {
                // Write to TDengine
                if let Err(e) = storage
                    .insert_telemetry(*channel_id, &message.points, message.is_total_call)
                    .await
                {
                    tracing::error!("Failed to insert telemetry: {}", e);
                }

                // Forward to Kafka
                if let Some(producer) = kafka_producer {
                    if let Err(e) = producer.publish_telemetry(*channel_id, message).await {
                        tracing::error!("Failed to publish telemetry to Kafka: {}", e);
                    }
                }
            }
            CollectedData::Telesignalling {
                channel_id,
                message,
            } => {
                // Write to TDengine
                if let Err(e) = storage
                    .insert_telesignalling(*channel_id, &message.points, message.is_total_call)
                    .await
                {
                    tracing::error!("Failed to insert telesignalling: {}", e);
                }

                // Forward to Kafka
                if let Some(producer) = kafka_producer {
                    if let Err(e) = producer.publish_telesignalling(*channel_id, message).await {
                        tracing::error!("Failed to publish telesignalling to Kafka: {}", e);
                    }
                }
            }
        }
    }
}
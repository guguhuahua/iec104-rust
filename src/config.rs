//! Configuration management

use serde::Deserialize;
use std::env;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    /// Service node name
    pub node_name: String,

    /// Kafka configuration
    pub kafka: KafkaConfig,

    /// TDengine configuration
    pub taos: TaosConfig,

    /// Redis configuration
    pub redis: RedisConfig,

    /// IEC 104 protocol configuration
    pub iec104: Iec104Config,
}

#[derive(Debug, Deserialize, Clone)]
pub struct KafkaConfig {
    pub brokers: String,
    pub group_id: String,
    pub config_topic: String,
    pub data_topic_prefix: String,
    pub enable_data_forward: bool,
}

#[derive(Debug, Deserialize, Clone)]
pub struct TaosConfig {
    pub dsn: String,
    pub db_5s: String,
    pub db_1m: String,
    pub db_10m: String,
    pub db_15m: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct RedisConfig {
    pub url: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Iec104Config {
    /// Acknowledgment frame threshold
    pub ack_threshold: u16,

    /// Test frame timeout (seconds)
    pub test_timeout_secs: u64,

    /// Connection timeout (seconds)
    pub connect_timeout_secs: u64,

    /// General interrogation interval (minutes)
    pub gi_interval_mins: u64,
}

impl Default for Iec104Config {
    fn default() -> Self {
        Self {
            ack_threshold: 4,
            test_timeout_secs: 10,
            connect_timeout_secs: 30,
            gi_interval_mins: 15,
        }
    }
}

impl Config {
    /// Load configuration from file
    pub fn from_file(path: &str) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: Config = toml::from_str(&content)?;
        Ok(config)
    }

    /// Load configuration from environment variables
    pub fn from_env() -> anyhow::Result<Self> {
        Ok(Config {
            node_name: env::var("NODE_NAME")
                .unwrap_or_else(|_| "iec104-collector".to_string()),

            kafka: KafkaConfig {
                brokers: env::var("KAFKA_BROKERS")?,
                group_id: env::var("KAFKA_GROUP_ID")?,
                config_topic: env::var("KAFKA_CONFIG_TOPIC")?,
                data_topic_prefix: env::var("KAFKA_DATA_TOPIC_PREFIX")
                    .unwrap_or_else(|_| "iec104.data".to_string()),
                enable_data_forward: env::var("KAFKA_ENABLE_DATA_FORWARD")
                    .unwrap_or_else(|_| "true".to_string())
                    .parse()?,
            },

            taos: TaosConfig {
                dsn: env::var("TAOS_DSN")?,
                db_5s: env::var("TAOS_DB_5S")?,
                db_1m: env::var("TAOS_DB_1M")?,
                db_10m: env::var("TAOS_DB_10M")?,
                db_15m: env::var("TAOS_DB_15M")?,
            },

            redis: RedisConfig {
                url: env::var("REDIS_URL")?,
            },

            iec104: Iec104Config::default(),
        })
    }
}
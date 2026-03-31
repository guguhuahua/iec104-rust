//! Messaging Module

mod kafka;
mod redis;

pub use kafka::{KafkaConfigConsumer, KafkaDataProducer, ChannelMessage};
pub use redis::RedisClient;
//! IEC 60870-5-104 Protocol Data Collector
//!
//! A high-performance data collection service for power/energy industry
//! using IEC 104 protocol.

pub mod config;
pub mod protocol;
pub mod connection;
pub mod storage;
pub mod messaging;
pub mod service;

pub use config::Config;
pub use service::collector::CollectorService;
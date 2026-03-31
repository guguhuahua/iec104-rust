//! Connection Management

pub mod manager;
mod channel;

pub use manager::{ConnectionManager, ChannelConfig, ActiveConnection};
pub use channel::Channel;
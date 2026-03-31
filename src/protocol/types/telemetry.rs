//! Telemetry Types (遥测)

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::{AsduHeader, InformationAddress, QualityDescriptor};

/// Telemetry Point (遥测数据点)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryPoint {
    /// Information object address
    pub address: InformationAddress,
    /// Measured value (IEEE 754 float)
    pub value: f32,
    /// Quality descriptor
    pub quality: QualityDescriptor,
    /// Timestamp (optional, for time-tagged data)
    pub timestamp: Option<DateTime<Utc>>,
}

impl TelemetryPoint {
    pub fn new(address: InformationAddress, value: f32, quality: QualityDescriptor) -> Self {
        Self {
            address,
            value,
            quality,
            timestamp: None,
        }
    }

    pub fn with_timestamp(mut self, ts: DateTime<Utc>) -> Self {
        self.timestamp = Some(ts);
        self
    }
}

/// Telemetry Message (遥测帧数据)
#[derive(Debug, Clone)]
pub struct TelemetryMessage {
    /// ASDU header
    pub header: AsduHeader,
    /// Telemetry points
    pub points: Vec<TelemetryPoint>,
    /// Is total call response
    pub is_total_call: bool,
}

impl TelemetryMessage {
    pub fn new(header: AsduHeader, points: Vec<TelemetryPoint>, is_total_call: bool) -> Self {
        Self {
            header,
            points,
            is_total_call,
        }
    }
}
//! Telesignalling Types (遥信)

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::{AsduHeader, InformationAddress, QualityDescriptor};

/// Switch State (开关状态)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum SwitchState {
    /// Off (分)
    Off = 0,
    /// On (合)
    On = 1,
    /// Intermediate state (中间状态)
    Intermediate = 2,
    /// Indeterminate (不确定)
    Indeterminate = 3,
}

impl From<u8> for SwitchState {
    fn from(value: u8) -> Self {
        match value & 0x03 {
            0 => SwitchState::Off,
            1 => SwitchState::On,
            2 => SwitchState::Intermediate,
            3 => SwitchState::Indeterminate,
            _ => SwitchState::Indeterminate,
        }
    }
}

/// Telesignalling Point (遥信数据点)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelesignallingPoint {
    /// Information object address
    pub address: InformationAddress,
    /// Switch state
    pub state: SwitchState,
    /// Quality descriptor
    pub quality: QualityDescriptor,
    /// Timestamp (optional)
    pub timestamp: Option<DateTime<Utc>>,
}

impl TelesignallingPoint {
    pub fn new(
        address: InformationAddress,
        state: SwitchState,
        quality: QualityDescriptor,
    ) -> Self {
        Self {
            address,
            state,
            quality,
            timestamp: None,
        }
    }
}

/// Telesignalling Message (遥信帧数据)
#[derive(Debug, Clone)]
pub struct TelesignallingMessage {
    /// ASDU header
    pub header: AsduHeader,
    /// Telesignalling points
    pub points: Vec<TelesignallingPoint>,
    /// Is total call response
    pub is_total_call: bool,
}
//! Telecontrol Types (遥控)

use serde::{Deserialize, Serialize};

use super::InformationAddress;

/// Control Command (遥控命令)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ControlCommand {
    Single(SingleCommand),
    Double(DoubleCommand),
}

/// Single Command (单命令)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SingleCommand {
    /// Information object address
    pub address: InformationAddress,
    /// On/Off state
    pub on: bool,
    /// Select/Execute
    pub select: bool,
    /// Qualifier
    pub qu: QualifierCommand,
}

impl SingleCommand {
    pub fn new(address: InformationAddress, on: bool, select: bool) -> Self {
        Self {
            address,
            on,
            select,
            qu: QualifierCommand::default(),
        }
    }
}

/// Double Command (双命令)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DoubleCommand {
    /// Information object address
    pub address: InformationAddress,
    /// Command value
    pub command: DoubleCommandValue,
    /// Select/Execute
    pub select: bool,
    /// Qualifier
    pub qu: QualifierCommand,
}

/// Double Command Value (双命令值)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum DoubleCommandValue {
    Off = 1,
    On = 2,
}

/// Qualifier of Command (命令品质限定词)
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct QualifierCommand {
    pub qu: u8,
}

/// General Interrogation Command (总召唤命令)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralInterrogationCommand {
    /// Common address
    pub common_address: u16,
    /// Qualifier (20=total, 21=station, etc.)
    pub qualifier: u8,
}

impl GeneralInterrogationCommand {
    pub fn new(common_address: u16, qualifier: u8) -> Self {
        Self {
            common_address,
            qualifier,
        }
    }

    pub fn total_call(common_address: u16) -> Self {
        Self::new(common_address, 20)
    }
}

/// Clock Synchronization Command (时钟同步命令)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClockSynchronizationCommand {
    /// Common address
    pub common_address: u16,
    /// Timestamp
    pub timestamp: chrono::DateTime<chrono::Utc>,
}
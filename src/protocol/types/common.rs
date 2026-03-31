//! Common IEC 104 Types

use serde::{Deserialize, Serialize};

/// Type Identifier (类型标识符)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TypeIdentifier {
    // Telesignalling (遥信)
    SinglePointInfo = 1,
    DoublePointInfo = 3,
    SinglePointInfoTime = 30,
    DoublePointInfoTime = 31,

    // Telemetry (遥测)
    NormalizedValue = 9,
    ScaledValue = 11,
    ShortFloat = 13,
    /// 归一化值(不带品质) - M_ME_ND-1
    NormalizedValueNoQuality = 21,

    // Telepulse (遥脉)
    DoubleFloat = 15,

    // Telecontrol (遥控)
    SingleCommand = 45,
    DoubleCommand = 46,

    // System (系统)
    EndOfInitialization = 70,
    GeneralInterrogation = 100,
    ElectricEnergyInterrogation = 101,
    ClockSynchronization = 103,
    ResetProcess = 105,

    // Unknown
    Unknown = 0,
}

impl From<u8> for TypeIdentifier {
    fn from(value: u8) -> Self {
        match value {
            1 => TypeIdentifier::SinglePointInfo,
            3 => TypeIdentifier::DoublePointInfo,
            30 => TypeIdentifier::SinglePointInfoTime,
            31 => TypeIdentifier::DoublePointInfoTime,
            9 => TypeIdentifier::NormalizedValue,
            11 => TypeIdentifier::ScaledValue,
            13 => TypeIdentifier::ShortFloat,
            15 => TypeIdentifier::DoubleFloat,
            21 => TypeIdentifier::NormalizedValueNoQuality,
            45 => TypeIdentifier::SingleCommand,
            46 => TypeIdentifier::DoubleCommand,
            70 => TypeIdentifier::EndOfInitialization,
            100 => TypeIdentifier::GeneralInterrogation,
            101 => TypeIdentifier::ElectricEnergyInterrogation,
            103 => TypeIdentifier::ClockSynchronization,
            105 => TypeIdentifier::ResetProcess,
            _ => TypeIdentifier::Unknown,
        }
    }
}

/// Transfer Reason (传送原因)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TransferReason {
    Periodic = 1,
    Background = 2,
    Spontaneous = 3,
    Initialized = 4,
    Request = 5,
    Activation = 6,
    ActivationConfirmation = 7,
    Deactivation = 8,
    DeactivationConfirmation = 9,
    Termination = 10,
    ReturnInfoLocal = 11,
    ReturnInfoRemote = 12,
    FileTransfer = 13,
    Unknown = 0,
}

impl From<u8> for TransferReason {
    fn from(value: u8) -> Self {
        match value {
            1 => TransferReason::Periodic,
            2 => TransferReason::Background,
            3 => TransferReason::Spontaneous,
            4 => TransferReason::Initialized,
            5 => TransferReason::Request,
            6 => TransferReason::Activation,
            7 => TransferReason::ActivationConfirmation,
            8 => TransferReason::Deactivation,
            9 => TransferReason::DeactivationConfirmation,
            10 => TransferReason::Termination,
            11 => TransferReason::ReturnInfoLocal,
            12 => TransferReason::ReturnInfoRemote,
            13 => TransferReason::FileTransfer,
            _ => TransferReason::Unknown,
        }
    }
}

/// ASDU Header (应用服务数据单元公共地址)
#[derive(Debug, Clone)]
pub struct AsduHeader {
    pub type_id: TypeIdentifier,
    pub sq: bool,
    pub num_objects: u8,
    pub transfer_reason: TransferReason,
    pub common_address: u16,
}

/// Information Object Address (信息对象地址, 3 bytes)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct InformationAddress(pub u32);

impl InformationAddress {
    pub fn new(value: u32) -> Self {
        Self(value)
    }
}

/// Quality Descriptor (品质描述词)
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct QualityDescriptor {
    /// Invalid (无效)
    pub iv: bool,
    /// Not current (非当前值)
    pub nt: bool,
    /// Substituted (被取代)
    pub sb: bool,
    /// Blocked (被闭锁)
    pub bl: bool,
}

impl QualityDescriptor {
    pub fn new(iv: bool, nt: bool, sb: bool, bl: bool) -> Self {
        Self { iv, nt, sb, bl }
    }

    pub fn is_valid(&self) -> bool {
        !self.iv && !self.nt && !self.sb && !self.bl
    }
}

impl From<u8> for QualityDescriptor {
    fn from(value: u8) -> Self {
        Self {
            iv: (value & 0x80) != 0,
            nt: (value & 0x40) != 0,
            sb: (value & 0x20) != 0,
            bl: (value & 0x10) != 0,
        }
    }
}

impl From<QualityDescriptor> for u8 {
    fn from(q: QualityDescriptor) -> Self {
        (q.iv as u8) << 7 | (q.nt as u8) << 6 | (q.sb as u8) << 5 | (q.bl as u8) << 4
    }
}
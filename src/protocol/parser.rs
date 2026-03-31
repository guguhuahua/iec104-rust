//! ASDU Parser

use chrono::{DateTime, TimeZone, Utc};
use tracing::warn;

use crate::protocol::types::*;

/// Parse 3-byte information object address
fn parse_io_address(data: &[u8]) -> u32 {
    u32::from_le_bytes([data[0], data[1], data[2], 0])
}

/// ASDU Parser for IEC 104
pub struct AsduParser;

impl AsduParser {
    /// Parse ASDU bytes into typed data
    pub fn parse(asdu: &[u8]) -> Option<ParsedAsdu> {
        if asdu.len() < 6 {
            warn!("ASDU too short: {} bytes", asdu.len());
            return None;
        }

        // Parse header
        let type_id = TypeIdentifier::from(asdu[0]);
        let sq = (asdu[1] & 0x80) != 0;
        let num_objects = asdu[1] & 0x7F;
        let transfer_reason = TransferReason::from(asdu[2]);
        let common_address = u16::from_le_bytes([asdu[4], asdu[5]]);

        let header = AsduHeader {
            type_id,
            sq,
            num_objects,
            transfer_reason,
            common_address,
        };

        let is_total_call = matches!(
            transfer_reason,
            TransferReason::Activation | TransferReason::Request
        );

        // Parse information objects based on type
        let data = match type_id {
            // Telemetry
            TypeIdentifier::ShortFloat => {
                Self::parse_telemetry_short_float(&header, &asdu[6..], sq)
            }
            TypeIdentifier::NormalizedValue => {
                Self::parse_telemetry_normalized(&header, &asdu[6..], sq)
            }
            TypeIdentifier::NormalizedValueNoQuality => {
                Self::parse_telemetry_normalized_no_quality(&header, &asdu[6..], sq)
            }
            TypeIdentifier::ScaledValue => {
                Self::parse_telemetry_scaled(&header, &asdu[6..], sq)
            }

            // Telesignalling
            TypeIdentifier::SinglePointInfo => {
                Self::parse_single_point(&header, &asdu[6..], sq)
            }
            TypeIdentifier::DoublePointInfo => {
                Self::parse_double_point(&header, &asdu[6..], sq)
            }
            // Telesignalling with timestamp
            TypeIdentifier::SinglePointInfoTime => {
                Self::parse_single_point_time(&header, &asdu[6..], sq)
            }
            TypeIdentifier::DoublePointInfoTime => {
                Self::parse_double_point_time(&header, &asdu[6..], sq)
            }

            // System
            TypeIdentifier::EndOfInitialization => {
                Some(AsduData::EndOfInitialization(asdu.get(6).copied().unwrap_or(0)))
            }
            TypeIdentifier::GeneralInterrogation
            | TypeIdentifier::ElectricEnergyInterrogation => {
                Some(AsduData::InterrogationResponse)
            }

            _ => {
                warn!("Unsupported type identifier: {:?}", type_id);
                None
            }
        };

        data.map(|d| ParsedAsdu {
            header,
            is_total_call,
            data: d,
        })
    }

    /// Parse short float telemetry (Type 13)
    fn parse_telemetry_short_float(
        header: &AsduHeader,
        data: &[u8],
        sq: bool,
    ) -> Option<AsduData> {
        let point_size = if sq { 5 } else { 7 }; // address(3) + value(4) + quality(1), but sq uses 3+4
        let expected_len = if sq {
            3 + header.num_objects as usize * 5 // first addr + (value+quality) * count
        } else {
            header.num_objects as usize * 7
        };
        if data.len() < expected_len {
            warn!(
                "Short float data too short: {} < {}",
                data.len(),
                expected_len
            );
            return None;
        }

        let mut points = Vec::with_capacity(header.num_objects as usize);
        let mut base_addr: u32 = 0;

        for i in 0..header.num_objects as usize {
            let (addr, value_offset) = if sq && i == 0 {
                base_addr = parse_io_address(&data[0..3]);
                (InformationAddress::new(base_addr), 3 + i * 5)
            } else if sq {
                base_addr += 1;
                (InformationAddress::new(base_addr), 3 + i * 5)
            } else {
                let offset = i * 7;
                let addr = parse_io_address(&data[offset..offset + 3]);
                (InformationAddress::new(addr), offset + 3)
            };

            let value = f32::from_le_bytes([
                data[value_offset],
                data[value_offset + 1],
                data[value_offset + 2],
                data[value_offset + 3],
            ]);
            let quality = QualityDescriptor::from(data[value_offset + 4]);

            points.push(TelemetryPoint::new(addr, value, quality));
        }

        Some(AsduData::Telemetry(TelemetryMessage::new(
            header.clone(),
            points,
            false,
        )))
    }

    /// Parse normalized value telemetry (Type 9)
    fn parse_telemetry_normalized(
        header: &AsduHeader,
        data: &[u8],
        sq: bool,
    ) -> Option<AsduData> {
        let point_size = if sq { 3 } else { 5 };
        let expected_len = if sq {
            3 + header.num_objects as usize * 3
        } else {
            header.num_objects as usize * 5
        };
        if data.len() < expected_len {
            return None;
        }

        let mut points = Vec::with_capacity(header.num_objects as usize);
        let mut base_addr: u32 = 0;

        for i in 0..header.num_objects as usize {
            let (addr, value_offset) = if sq && i == 0 {
                base_addr = parse_io_address(&data[0..3]);
                (InformationAddress::new(base_addr), 3 + i * 3)
            } else if sq {
                base_addr += 1;
                (InformationAddress::new(base_addr), 3 + i * 3)
            } else {
                let offset = i * 5;
                let addr = parse_io_address(&data[offset..offset + 3]);
                (InformationAddress::new(addr), offset + 3)
            };

            let raw = i16::from_le_bytes([data[value_offset], data[value_offset + 1]]);
            let value = raw as f32 / 32768.0;
            let quality = QualityDescriptor::from(data[value_offset + 2]);

            points.push(TelemetryPoint::new(addr, value, quality));
        }

        Some(AsduData::Telemetry(TelemetryMessage::new(
            header.clone(),
            points,
            false,
        )))
    }

    /// Parse scaled value telemetry (Type 11)
    fn parse_telemetry_scaled(
        header: &AsduHeader,
        data: &[u8],
        sq: bool,
    ) -> Option<AsduData> {
        let point_size = if sq { 3 } else { 5 };
        let expected_len = if sq {
            3 + header.num_objects as usize * 3
        } else {
            header.num_objects as usize * 5
        };
        if data.len() < expected_len {
            return None;
        }

        let mut points = Vec::with_capacity(header.num_objects as usize);
        let mut base_addr: u32 = 0;

        for i in 0..header.num_objects as usize {
            let (addr, value_offset) = if sq && i == 0 {
                base_addr = parse_io_address(&data[0..3]);
                (InformationAddress::new(base_addr), 3 + i * 3)
            } else if sq {
                base_addr += 1;
                (InformationAddress::new(base_addr), 3 + i * 3)
            } else {
                let offset = i * 5;
                let addr = parse_io_address(&data[offset..offset + 3]);
                (InformationAddress::new(addr), offset + 3)
            };

            let value = i16::from_le_bytes([data[value_offset], data[value_offset + 1]]) as f32;
            let quality = QualityDescriptor::from(data[value_offset + 2]);

            points.push(TelemetryPoint::new(addr, value, quality));
        }

        Some(AsduData::Telemetry(TelemetryMessage::new(
            header.clone(),
            points,
            false,
        )))
    }

    /// Parse normalized value telemetry without quality (Type 21 - M_ME_ND-1)
    fn parse_telemetry_normalized_no_quality(
        header: &AsduHeader,
        data: &[u8],
        sq: bool,
    ) -> Option<AsduData> {
        // 类型21: 地址(3) + 归一化值(2)，无品质描述
        let expected_len = if sq {
            5 + (header.num_objects as usize - 1) * 2 // 第一个: 地址+值, 后续: 值
        } else {
            header.num_objects as usize * 5
        };
        if data.len() < expected_len {
            warn!(
                "Normalized no-quality data too short: {} < {}",
                data.len(),
                expected_len
            );
            return None;
        }

        let mut points = Vec::with_capacity(header.num_objects as usize);
        let mut base_addr: u32 = 0;

        for i in 0..header.num_objects as usize {
            let (addr, value_offset) = if sq && i == 0 {
                base_addr = parse_io_address(&data[0..3]);
                (InformationAddress::new(base_addr), 3)
            } else if sq {
                base_addr += 1;
                (InformationAddress::new(base_addr), 5 + (i - 1) * 2)
            } else {
                let offset = i * 5;
                let addr = parse_io_address(&data[offset..offset + 3]);
                (InformationAddress::new(addr), offset + 3)
            };

            let raw = i16::from_le_bytes([data[value_offset], data[value_offset + 1]]);
            let value = raw as f32 / 32768.0;
            // 无品质描述，默认有效
            let quality = QualityDescriptor::default();

            points.push(TelemetryPoint::new(addr, value, quality));
        }

        Some(AsduData::Telemetry(TelemetryMessage::new(
            header.clone(),
            points,
            false,
        )))
    }

    /// Parse single point telesignalling (Type 1)
    fn parse_single_point(header: &AsduHeader, data: &[u8], sq: bool) -> Option<AsduData> {
        let expected_len = if sq {
            3 + header.num_objects as usize
        } else {
            header.num_objects as usize * 4
        };
        if data.len() < expected_len {
            return None;
        }

        let mut points = Vec::with_capacity(header.num_objects as usize);
        let mut base_addr: u32 = 0;

        for i in 0..header.num_objects as usize {
            let (addr, value_offset) = if sq && i == 0 {
                base_addr = parse_io_address(&data[0..3]);
                (InformationAddress::new(base_addr), 3 + i)
            } else if sq {
                base_addr += 1;
                (InformationAddress::new(base_addr), 3 + i)
            } else {
                let offset = i * 4;
                let addr = parse_io_address(&data[offset..offset + 3]);
                (InformationAddress::new(addr), offset + 3)
            };

            let state = if data[value_offset] & 0x01 != 0 {
                SwitchState::On
            } else {
                SwitchState::Off
            };
            let quality = QualityDescriptor::from(data[value_offset]);

            points.push(TelesignallingPoint::new(addr, state, quality));
        }

        Some(AsduData::Telesignalling(TelesignallingMessage {
            header: header.clone(),
            points,
            is_total_call: false,
        }))
    }

    /// Parse double point telesignalling (Type 3)
    fn parse_double_point(header: &AsduHeader, data: &[u8], sq: bool) -> Option<AsduData> {
        let expected_len = if sq {
            3 + header.num_objects as usize
        } else {
            header.num_objects as usize * 4
        };
        if data.len() < expected_len {
            return None;
        }

        let mut points = Vec::with_capacity(header.num_objects as usize);
        let mut base_addr: u32 = 0;

        for i in 0..header.num_objects as usize {
            let (addr, value_offset) = if sq && i == 0 {
                base_addr = parse_io_address(&data[0..3]);
                (InformationAddress::new(base_addr), 3 + i)
            } else if sq {
                base_addr += 1;
                (InformationAddress::new(base_addr), 3 + i)
            } else {
                let offset = i * 4;
                let addr = parse_io_address(&data[offset..offset + 3]);
                (InformationAddress::new(addr), offset + 3)
            };

            let state = SwitchState::from(data[value_offset]);
            let quality = QualityDescriptor::from(data[value_offset]);

            points.push(TelesignallingPoint::new(addr, state, quality));
        }

        Some(AsduData::Telesignalling(TelesignallingMessage {
            header: header.clone(),
            points,
            is_total_call: false,
        }))
    }

    /// Parse single point telesignalling with CP56Time2a timestamp (Type 30)
    /// 带时标的单点信息
    /// Format: 地址(3) + SIQ(1) + CP56Time2a(7) = 11 bytes per object (SQ=0)
    fn parse_single_point_time(header: &AsduHeader, data: &[u8], sq: bool) -> Option<AsduData> {
        // 带时标时，SQ 通常为 0，每个信息对象 11 字节
        // 地址(3) + SIQ(1) + 时标(7) = 11
        if sq {
            // SQ=1 时: 首地址(3) + (SIQ+时标)(8) * N
            let expected_len = 3 + header.num_objects as usize * 8;
            if data.len() < expected_len {
                warn!(
                    "Single point time (SQ=1) data too short: {} < {}",
                    data.len(),
                    expected_len
                );
                return None;
            }
        } else {
            // SQ=0 时: (地址+SIQ+时标)(11) * N
            let expected_len = header.num_objects as usize * 11;
            if data.len() < expected_len {
                warn!(
                    "Single point time data too short: {} < {}",
                    data.len(),
                    expected_len
                );
                return None;
            }
        }

        let mut points = Vec::with_capacity(header.num_objects as usize);
        let mut base_addr: u32 = 0;

        for i in 0..header.num_objects as usize {
            let (addr, siq_offset, time_offset) = if sq && i == 0 {
                base_addr = parse_io_address(&data[0..3]);
                (InformationAddress::new(base_addr), 3 + i * 8, 3 + i * 8 + 1)
            } else if sq {
                base_addr += 1;
                (InformationAddress::new(base_addr), 3 + i * 8, 3 + i * 8 + 1)
            } else {
                let offset = i * 11;
                let addr = parse_io_address(&data[offset..offset + 3]);
                (InformationAddress::new(addr), offset + 3, offset + 4)
            };

            let state = if data[siq_offset] & 0x01 != 0 {
                SwitchState::On
            } else {
                SwitchState::Off
            };
            let quality = QualityDescriptor::from(data[siq_offset]);
            let timestamp = Self::parse_cp56time2a(&data[time_offset..time_offset + 7]);

            let mut point = TelesignallingPoint::new(addr, state, quality);
            point.timestamp = timestamp;
            points.push(point);
        }

        Some(AsduData::Telesignalling(TelesignallingMessage {
            header: header.clone(),
            points,
            is_total_call: false,
        }))
    }

    /// Parse double point telesignalling with CP56Time2a timestamp (Type 31)
    /// 带时标的双点信息
    /// Format: 地址(3) + DIQ(1) + CP56Time2a(7) = 11 bytes per object (SQ=0)
    fn parse_double_point_time(header: &AsduHeader, data: &[u8], sq: bool) -> Option<AsduData> {
        if sq {
            let expected_len = 3 + header.num_objects as usize * 8;
            if data.len() < expected_len {
                warn!(
                    "Double point time (SQ=1) data too short: {} < {}",
                    data.len(),
                    expected_len
                );
                return None;
            }
        } else {
            let expected_len = header.num_objects as usize * 11;
            if data.len() < expected_len {
                warn!(
                    "Double point time data too short: {} < {}",
                    data.len(),
                    expected_len
                );
                return None;
            }
        }

        let mut points = Vec::with_capacity(header.num_objects as usize);
        let mut base_addr: u32 = 0;

        for i in 0..header.num_objects as usize {
            let (addr, diq_offset, time_offset) = if sq && i == 0 {
                base_addr = parse_io_address(&data[0..3]);
                (InformationAddress::new(base_addr), 3 + i * 8, 3 + i * 8 + 1)
            } else if sq {
                base_addr += 1;
                (InformationAddress::new(base_addr), 3 + i * 8, 3 + i * 8 + 1)
            } else {
                let offset = i * 11;
                let addr = parse_io_address(&data[offset..offset + 3]);
                (InformationAddress::new(addr), offset + 3, offset + 4)
            };

            let state = SwitchState::from(data[diq_offset]);
            let quality = QualityDescriptor::from(data[diq_offset]);
            let timestamp = Self::parse_cp56time2a(&data[time_offset..time_offset + 7]);

            let mut point = TelesignallingPoint::new(addr, state, quality);
            point.timestamp = timestamp;
            points.push(point);
        }

        Some(AsduData::Telesignalling(TelesignallingMessage {
            header: header.clone(),
            points,
            is_total_call: false,
        }))
    }

    /// Parse CP56Time2a timestamp
    pub fn parse_cp56time2a(data: &[u8]) -> Option<DateTime<Utc>> {
        if data.len() < 7 {
            return None;
        }

        let millis = u16::from_le_bytes([data[0], data[1]]) as u32;
        let minute = (data[2] & 0x3F) as u32;
        let hour = (data[3] & 0x1F) as u32;
        let day = (data[4] & 0x1F) as u32;
        let month = ((data[5] & 0x0F) as u32).max(1);
        let year = ((data[6] as u32) + 2000).min(2099);

        Utc.with_ymd_and_hms(year as i32, month, day, hour, minute, 0)
            .single()
            .map(|dt| dt + chrono::Duration::milliseconds(millis as i64))
    }
}

/// Parsed ASDU
#[derive(Debug, Clone)]
pub struct ParsedAsdu {
    pub header: AsduHeader,
    pub is_total_call: bool,
    pub data: AsduData,
}

/// ASDU Data variants
#[derive(Debug, Clone)]
pub enum AsduData {
    Telemetry(TelemetryMessage),
    Telesignalling(TelesignallingMessage),
    EndOfInitialization(u8),
    InterrogationResponse,
}
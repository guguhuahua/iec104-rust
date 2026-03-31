//! IEC 104 Protocol Codec

use bytes::{Buf, BufMut, BytesMut};
use std::io::{self, ErrorKind};
use tokio_util::codec::{Decoder, Encoder};

/// IEC 104 Frame
#[derive(Debug, Clone)]
pub enum Iec104Frame {
    /// I-Frame - Information frame
    Information(IFrame),
    /// S-Frame - Supervisory frame
    Supervisory(SFrame),
    /// U-Frame - Unnumbered frame
    Unnumbered(UFrame),
}

/// I-Frame (Information Frame)
#[derive(Debug, Clone)]
pub struct IFrame {
    pub send_seq: u16,
    pub recv_seq: u16,
    pub asdu: Vec<u8>,
}

/// S-Frame (Supervisory Frame)
#[derive(Debug, Clone)]
pub struct SFrame {
    pub recv_seq: u16,
}

/// U-Frame (Unnumbered Frame)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UFrame {
    /// STARTDT act
    StartDtAct,
    /// STARTDT con
    StartDtCon,
    /// STOPDT act
    StopDtAct,
    /// STOPDT con
    StopDtCon,
    /// TESTFR act
    TestFrAct,
    /// TESTFR con
    TestFrCon,
}

impl UFrame {
    /// Create from control byte
    pub fn from_control(control: u8) -> Option<Self> {
        // U帧: 低2位必须是11 (0x03)
        if control & 0x03 != 0x03 {
            return None;
        }
        match control {
            0x07 => Some(UFrame::StartDtAct),
            0x0B => Some(UFrame::StartDtCon),
            0x13 => Some(UFrame::StopDtAct),
            0x23 => Some(UFrame::StopDtCon),
            0x43 => Some(UFrame::TestFrAct),
            0x83 => Some(UFrame::TestFrCon),
            _ => None,
        }
    }

    /// Convert to control bytes
    pub fn to_control(&self) -> [u8; 4] {
        let ctrl = match self {
            UFrame::StartDtAct => 0x07,
            UFrame::StartDtCon => 0x0B,
            UFrame::StopDtAct => 0x13,
            UFrame::StopDtCon => 0x23,
            UFrame::TestFrAct => 0x43,
            UFrame::TestFrCon => 0x83,
        };
        [ctrl, 0x00, 0x00, 0x00]
    }
}

/// IEC 104 Codec
#[derive(Default)]
pub struct Iec104Codec;

impl Iec104Codec {
    pub fn new() -> Self {
        Self
    }
}

impl Decoder for Iec104Codec {
    type Item = Iec104Frame;
    type Error = io::Error;

    fn decode(&mut self, src: &mut BytesMut) -> Result<Option<Self::Item>, Self::Error> {
        // Check start byte
        if src.is_empty() {
            return Ok(None);
        }

        if src[0] != 0x68 {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("Invalid start byte: 0x{:02X}", src[0]),
            ));
        }

        // Need at least 2 bytes for length
        if src.len() < 2 {
            return Ok(None);
        }

        let length = src[1] as usize;

        // Validate length (max 253 for APDU)
        if length > 253 {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("Invalid length: {}", length),
            ));
        }

        // Check if complete frame arrived
        if src.len() < length + 2 {
            return Ok(None);
        }

        // Split frame data
        let frame_data = src.split_to(length + 2);

        // Parse control field
        let control = &frame_data[2..6];
        let frame_type = control[0] & 0x03;

        let frame = match frame_type {
            1 => {
                // S-Frame
                let recv_seq = ((control[3] as u16) << 8 | control[2] as u16) >> 1;
                Iec104Frame::Supervisory(SFrame { recv_seq })
            }
            3 => {
                // U-Frame
                match UFrame::from_control(control[0]) {
                    Some(u_frame) => Iec104Frame::Unnumbered(u_frame),
                    None => {
                        return Err(io::Error::new(
                            ErrorKind::InvalidData,
                            format!("Unknown U-frame type: 0x{:02X}", control[0]),
                        ))
                    }
                }
            }
            _ => {
                // I-Frame
                let send_seq = ((control[1] as u16) << 8 | control[0] as u16) >> 1;
                let recv_seq = ((control[3] as u16) << 8 | control[2] as u16) >> 1;
                let asdu = frame_data[6..].to_vec();
                Iec104Frame::Information(IFrame {
                    send_seq,
                    recv_seq,
                    asdu,
                })
            }
        };

        Ok(Some(frame))
    }
}

impl Encoder<Vec<u8>> for Iec104Codec {
    type Error = io::Error;

    fn encode(&mut self, item: Vec<u8>, dst: &mut BytesMut) -> Result<(), Self::Error> {
        if item.len() > 253 {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "APDU too long",
            ));
        }

        dst.put_u8(0x68);
        dst.put_u8(item.len() as u8);
        dst.put_slice(&item);
        Ok(())
    }
}

/// Frame builder for encoding frames
pub struct FrameBuilder;

impl FrameBuilder {
    /// Build U-Frame
    pub fn build_u(frame: UFrame) -> Vec<u8> {
        frame.to_control().to_vec()
    }

    /// Build S-Frame
    pub fn build_s(recv_seq: u16) -> Vec<u8> {
        let recv = recv_seq << 1;
        vec![0x01, 0x00, (recv & 0xFF) as u8, (recv >> 8) as u8]
    }

    /// Build I-Frame
    pub fn build_i(send_seq: u16, recv_seq: u16, asdu: &[u8]) -> Vec<u8> {
        let send = send_seq << 1;
        let recv = recv_seq << 1;

        let mut buf = Vec::with_capacity(4 + asdu.len());
        buf.push((send & 0xFF) as u8);
        buf.push((send >> 8) as u8);
        buf.push((recv & 0xFF) as u8);
        buf.push((recv >> 8) as u8);
        buf.extend_from_slice(asdu);
        buf
    }
}
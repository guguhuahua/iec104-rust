//! IEC 104 Session Management

use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU8, Ordering};
use tokio::sync::Mutex;

/// Session configuration
#[derive(Debug, Clone)]
pub struct SessionConfig {
    /// Acknowledgment frame threshold
    pub ack_threshold: u16,
    /// Test frame timeout (seconds)
    pub test_timeout_secs: u64,
    /// Connection timeout (seconds)
    pub connect_timeout_secs: u64,
    /// Maximum unacknowledged frames
    pub max_unacked_frames: u16,
    /// Common address
    pub common_address: u16,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            ack_threshold: 4,
            test_timeout_secs: 10,
            connect_timeout_secs: 30,
            max_unacked_frames: 12,
            common_address: 1,
        }
    }
}

/// IEC 104 Session State
pub struct Iec104Session {
    /// Remote address identifier
    pub remote_addr: String,

    /// Send sequence number (0-32767)
    send_seq: AtomicU16,

    /// Receive sequence number (0-32767)
    recv_seq: AtomicU16,

    /// Connection state
    connected: AtomicBool,

    /// Started state (received STARTDT con)
    started: AtomicBool,

    /// Test frame counter
    test_frame_count: AtomicU8,

    /// S-frame acknowledgment lock
    s_frame_mutex: Mutex<()>,

    /// Session configuration
    pub config: SessionConfig,
}

impl Iec104Session {
    /// Create a new session
    pub fn new(remote_addr: String, config: SessionConfig) -> Self {
        Self {
            remote_addr,
            send_seq: AtomicU16::new(0),
            recv_seq: AtomicU16::new(0),
            connected: AtomicBool::new(false),
            started: AtomicBool::new(false),
            test_frame_count: AtomicU8::new(0),
            s_frame_mutex: Mutex::new(()),
            config,
        }
    }

    /// Get send sequence and increment
    pub fn next_send_seq(&self) -> u16 {
        let seq = self.send_seq.fetch_add(1, Ordering::SeqCst);
        if seq >= 32767 {
            self.send_seq.store(0, Ordering::SeqCst);
        }
        seq
    }

    /// Update receive sequence
    pub fn update_recv_seq(&self, seq: u16) -> u16 {
        let next = if seq >= 32767 { 0 } else { seq + 1 };
        self.recv_seq.store(next, Ordering::SeqCst);
        next
    }

    /// Get current receive sequence
    pub fn get_recv_seq(&self) -> u16 {
        self.recv_seq.load(Ordering::SeqCst)
    }

    /// Get current send sequence (without increment)
    pub fn get_send_seq(&self) -> u16 {
        self.send_seq.load(Ordering::SeqCst)
    }

    /// Build I-frame control field
    pub fn build_i_control(&self) -> [u8; 4] {
        let send = self.next_send_seq() << 1;
        let recv = self.get_recv_seq() << 1;
        [
            (send & 0xFF) as u8,
            (send >> 8) as u8,
            (recv & 0xFF) as u8,
            (recv >> 8) as u8,
        ]
    }

    /// Build S-frame control field
    pub fn build_s_control(&self) -> [u8; 4] {
        let recv = self.get_recv_seq() << 1;
        [0x01, 0x00, (recv & 0xFF) as u8, (recv >> 8) as u8]
    }

    /// Check if session is connected
    pub fn is_connected(&self) -> bool {
        self.connected.load(Ordering::SeqCst)
    }

    /// Set connection state
    pub fn set_connected(&self, value: bool) {
        self.connected.store(value, Ordering::SeqCst);
        if !value {
            self.started.store(false, Ordering::SeqCst);
        }
    }

    /// Check if session is started
    pub fn is_started(&self) -> bool {
        self.started.load(Ordering::SeqCst)
    }

    /// Set started state
    pub fn set_started(&self, value: bool) {
        self.started.store(value, Ordering::SeqCst);
    }

    /// Increment test frame counter
    /// Returns true if threshold exceeded (should disconnect)
    pub fn increment_test_count(&self) -> bool {
        let count = self.test_frame_count.fetch_add(1, Ordering::SeqCst);
        count >= 3
    }

    /// Reset test frame counter
    pub fn reset_test_count(&self) {
        self.test_frame_count.store(0, Ordering::SeqCst);
    }

    /// Reset session state
    pub fn reset(&self) {
        self.send_seq.store(0, Ordering::SeqCst);
        self.recv_seq.store(0, Ordering::SeqCst);
        self.test_frame_count.store(0, Ordering::SeqCst);
        self.started.store(false, Ordering::SeqCst);
    }

    /// Get S-frame mutex for synchronization
    pub fn s_frame_lock(&self) -> &Mutex<()> {
        &self.s_frame_mutex
    }
}
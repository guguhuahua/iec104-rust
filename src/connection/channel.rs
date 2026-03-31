//! Channel implementation

use std::sync::Arc;
use tokio::net::TcpStream;
use tokio_util::codec::Framed;
use futures_util::{SinkExt, StreamExt};

use crate::protocol::{
    codec::{Iec104Codec, Iec104Frame, FrameBuilder, UFrame},
    session::Iec104Session,
    parser::AsduParser,
};
use crate::connection::manager::ChannelConfig;
use crate::service::collector::CollectedData;

/// Channel state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelState {
    Disconnected,
    Connecting,
    Connected,
    Started,
}

/// Channel handler
pub struct Channel {
    config: ChannelConfig,
    session: Arc<Iec104Session>,
}

impl Channel {
    pub fn new(config: ChannelConfig, session: Arc<Iec104Session>) -> Self {
        Self { config, session }
    }

    /// Run channel connection loop
    pub async fn run(self, mut data_tx: tokio::sync::mpsc::Sender<CollectedData>) {
        loop {
            if !self.config.enabled {
                tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
                continue;
            }

            match self.connect_and_run(&mut data_tx).await {
                Ok(_) => {
                    tracing::info!("Channel {} disconnected normally", self.config.id);
                }
                Err(e) => {
                    tracing::error!("Channel {} error: {}", self.config.id, e);
                }
            }

            self.session.reset();

            // Reconnect delay
            tokio::time::sleep(tokio::time::Duration::from_secs(10)).await;
        }
    }

    /// Connect and run the main loop
    async fn connect_and_run(
        &self,
        data_tx: &mut tokio::sync::mpsc::Sender<CollectedData>,
    ) -> anyhow::Result<()> {
        let addr = format!("{}:{}", self.config.host, self.config.port);

        tracing::info!("Connecting to {}...", addr);

        let stream = tokio::time::timeout(
            tokio::time::Duration::from_secs(30),
            TcpStream::connect(&addr),
        )
        .await??;

        let mut framed = Framed::new(stream, Iec104Codec::new());

        self.session.set_connected(true);
        tracing::info!("Connected to {}", addr);

        // Send STARTDT act
        let start_frame = FrameBuilder::build_u(UFrame::StartDtAct);
        framed.send(start_frame).await?;

        let mut test_interval = tokio::time::interval(tokio::time::Duration::from_secs(15));

        loop {
            tokio::select! {
                frame = framed.next() => {
                    match frame {
                        Some(Ok(frame)) => {
                            self.handle_frame(frame, data_tx).await;
                        }
                        Some(Err(e)) => {
                            tracing::error!("Frame error: {}", e);
                            break;
                        }
                        None => {
                            tracing::info!("Connection closed by remote");
                            break;
                        }
                    }
                }
                _ = test_interval.tick() => {
                    if self.session.is_started() {
                        if self.session.increment_test_count() {
                            tracing::warn!("Test frame timeout, disconnecting");
                            break;
                        }
                        let test_frame = FrameBuilder::build_u(UFrame::TestFrAct);
                        framed.send(test_frame).await?;
                    }
                }
            }
        }

        self.session.set_connected(false);
        Ok(())
    }

    /// Handle received frame
    async fn handle_frame(
        &self,
        frame: Iec104Frame,
        data_tx: &mut tokio::sync::mpsc::Sender<CollectedData>,
    ) {
        match frame {
            Iec104Frame::Unnumbered(u_frame) => {
                match u_frame {
                    UFrame::StartDtCon => {
                        tracing::info!("Channel {} started", self.config.id);
                        self.session.set_started(true);
                    }
                    UFrame::TestFrCon => {
                        self.session.reset_test_count();
                    }
                    _ => {}
                }
            }
            Iec104Frame::Information(i_frame) => {
                self.session.update_recv_seq(i_frame.recv_seq);

                if let Some(parsed) = AsduParser::parse(&i_frame.asdu) {
                    match parsed.data {
                        crate::protocol::parser::AsduData::Telemetry(msg) => {
                            if let Err(e) = data_tx
                                .send(CollectedData::Telemetry {
                                    channel_id: self.config.id,
                                    message: msg,
                                })
                                .await
                            {
                                tracing::error!("Failed to send telemetry data: {}", e);
                            }
                        }
                        crate::protocol::parser::AsduData::Telesignalling(msg) => {
                            if let Err(e) = data_tx
                                .send(CollectedData::Telesignalling {
                                    channel_id: self.config.id,
                                    message: msg,
                                })
                                .await
                            {
                                tracing::error!("Failed to send telesignalling data: {}", e);
                            }
                        }
                        _ => {}
                    }
                }
            }
            Iec104Frame::Supervisory(s_frame) => {
                tracing::trace!("S-frame received, seq={}", s_frame.recv_seq);
            }
        }
    }
}
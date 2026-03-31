//! IEC 104 连接测试

use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio_util::codec::Framed;
use futures_util::{SinkExt, StreamExt};

use iec104_collector::protocol::{
    codec::{Iec104Codec, Iec104Frame, FrameBuilder, UFrame},
    session::{Iec104Session, SessionConfig},
    parser::AsduParser,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 初始化日志 - 显示所有级别
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .with_target(false)
        .init();

    let addr = "127.0.0.1:6666";
    println!("========================================");
    println!("IEC 104 连接测试");
    println!("目标地址: {}", addr);
    println!("========================================\n");

    // 创建会话
    let config = SessionConfig {
        common_address: 1,
        ..Default::default()
    };
    let session = Arc::new(Iec104Session::new(addr.to_string(), config));

    // 连接 TCP
    println!("[*] 正在连接 TCP...");
    let stream = match tokio::time::timeout(
        Duration::from_secs(10),
        TcpStream::connect(addr)
    ).await {
        Ok(Ok(stream)) => {
            println!("[+] TCP 连接成功!");
            stream
        }
        Ok(Err(e)) => {
            println!("[-] TCP 连接失败: {}", e);
            return Err(e.into());
        }
        Err(_) => {
            println!("[-] TCP 连接超时");
            return Err(anyhow::anyhow!("连接超时"));
        }
    };

    let mut framed = Framed::new(stream, Iec104Codec::new());
    session.set_connected(true);

    // 发送 STARTDT act
    println!("[*] 发送 STARTDT act...");
    let start_frame = FrameBuilder::build_u(UFrame::StartDtAct);
    framed.send(start_frame).await?;

    // 启动测试帧定时器
    let mut test_interval = tokio::time::interval(Duration::from_secs(15));
    let mut recv_count = 0u32;
    let mut telemetry_count = 0u32;
    let mut signal_count = 0u32;

    println!("[*] 开始接收数据...\n");

    loop {
        tokio::select! {
            frame = framed.next() => {
                match frame {
                    Some(Ok(frame)) => {
                        recv_count += 1;
                        handle_frame(frame, &session, &mut telemetry_count, &mut signal_count).await;
                    }
                    Some(Err(e)) => {
                        println!("[-] 帧解析错误: {}", e);
                        break;
                    }
                    None => {
                        println!("[!] 连接已关闭");
                        break;
                    }
                }
            }
            _ = test_interval.tick() => {
                if session.is_started() {
                    println!("[*] 发送 TESTFR act");
                    let test_frame = FrameBuilder::build_u(UFrame::TestFrAct);
                    framed.send(test_frame).await?;
                }
            }
        }
    }

    println!("\n========================================");
    println!("统计信息:");
    println!("  接收帧数: {}", recv_count);
    println!("  遥测点数: {}", telemetry_count);
    println!("  遥信点数: {}", signal_count);
    println!("========================================");

    Ok(())
}

async fn handle_frame(
    frame: Iec104Frame,
    session: &Arc<Iec104Session>,
    telemetry_count: &mut u32,
    signal_count: &mut u32,
) {
    match frame {
        Iec104Frame::Unnumbered(u_frame) => {
            match u_frame {
                UFrame::StartDtCon => {
                    println!("[+] 收到 STARTDT con - 会话已启动");
                    session.set_started(true);
                }
                UFrame::TestFrCon => {
                    println!("[+] 收到 TESTFR con");
                    session.reset_test_count();
                }
                _ => {
                    println!("[.] 收到 U帧: {:?}", u_frame);
                }
            }
        }
        Iec104Frame::Information(i_frame) => {
            session.update_recv_seq(i_frame.recv_seq);

            if let Some(parsed) = AsduParser::parse(&i_frame.asdu) {
                match parsed.data {
                    iec104_collector::protocol::parser::AsduData::Telemetry(msg) => {
                        *telemetry_count += msg.points.len() as u32;
                        println!("[📊] 遥测 (Type {:?}): {} 个点, 原因: {:?}",
                            parsed.header.type_id,
                            msg.points.len(),
                            parsed.header.transfer_reason
                        );
                        // 打印前3个点
                        for (i, p) in msg.points.iter().take(3).enumerate() {
                            println!("     [{}] 地址={} 值={:.3} 质量=IV:{} NT:{}",
                                i, p.address.0, p.value, p.quality.iv, p.quality.nt
                            );
                        }
                        if msg.points.len() > 3 {
                            println!("     ... 共 {} 个点", msg.points.len());
                        }
                    }
                    iec104_collector::protocol::parser::AsduData::Telesignalling(msg) => {
                        *signal_count += msg.points.len() as u32;
                        println!("[📡] 遥信 (Type {:?}): {} 个点, 原因: {:?}",
                            parsed.header.type_id,
                            msg.points.len(),
                            parsed.header.transfer_reason
                        );
                        for (i, p) in msg.points.iter().take(3).enumerate() {
                            println!("     [{}] 地址={} 状态={:?} 质量=IV:{}",
                                i, p.address.0, p.state, p.quality.iv
                            );
                        }
                    }
                    iec104_collector::protocol::parser::AsduData::EndOfInitialization(coi) => {
                        println!("[🔧] 初始化结束: COI={}", coi);
                    }
                    iec104_collector::protocol::parser::AsduData::InterrogationResponse => {
                        println!("[📋] 总召唤响应");
                    }
                }
            } else {
                println!("[?] 无法解析的 I帧, 长度: {}", i_frame.asdu.len());
            }
        }
        Iec104Frame::Supervisory(s_frame) => {
            println!("[S] 收到 S帧: recv_seq={}", s_frame.recv_seq);
        }
    }
}
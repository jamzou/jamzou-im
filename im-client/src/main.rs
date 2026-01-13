use im_sdk::message::{ImMessage, MessageType};
use im_sdk::connect;
use chrono::Utc;
use tokio::signal;
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let (sender, mut receiver) = connect("127.0.0.1:7082").await?;

    // 收消息任务
    tokio::spawn(async move {
        let _ = receiver
            .recv_loop(|msg| {
                println!("recv: {:?}", msg);
            })
            .await;
    });

    // 发一条文本消息
    let msg = ImMessage {
        from: "user1".into(),
        to: "user2".into(),
        msg_type: MessageType::Text,
        content: "你好，世界".into(),
        timestamp: Utc::now().timestamp(),
    };

    sender.send(&msg).await?;

    println!("im-client 已连接，按 Ctrl+C 退出");

    // 等待 Ctrl+C 信号，不返回就不会退出
    signal::ctrl_c().await?;
    println!("收到退出信号，客户端结束");
    Ok(())
    
}


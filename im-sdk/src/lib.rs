// ... existing code ...
pub mod message;
use message::ImMessage;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::sync::broadcast;

#[allow(dead_code)]
async fn handle_client(
    stream: TcpStream,
    tx: Arc<broadcast::Sender<ImMessage>>,
    mut rx: broadcast::Receiver<ImMessage>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // 使用 into_split() 获取拥有所有权的 reader 和 writer
    let (reader, mut writer) = stream.into_split();
    let mut reader = BufReader::new(reader);

    // 读消息任务
    let tx_clone = tx.clone();
    let mut reader_task = tokio::spawn(async move {
        let mut line = String::new();
        loop {
            line.clear();
            let n = reader.read_line(&mut line).await?;
            if n == 0 {
                break;
            }
            let msg: ImMessage = match serde_json::from_str(line.trim_end()) {
                Ok(m) => m,
                Err(e) => {
                    eprintln!("json parse error: {e:?}");
                    continue;
                }
            };

            // 转发给所有订阅者
            let _ = tx_clone.send(msg);
        }
        Ok::<(), std::io::Error>(())
    });

    // 写消息任务：从广播中拿消息写回客户端
    let mut writer_task = tokio::spawn(async move {
        loop {
            let msg = match rx.recv().await {
                Ok(m) => m,
                Err(broadcast::error::RecvError::Lagged(n)) => {
                    eprintln!("client lagged {n} messages");
                    continue;
                }
                Err(broadcast::error::RecvError::Closed) => break,
            };

            let json = serde_json::to_string(&msg).unwrap();
            if let Err(e) = writer_task_inner(&mut writer, &json).await {
                eprintln!("write error: {e:?}");
                break;
            }
        }
        Ok::<(), std::io::Error>(())
    });

    tokio::select! {
        _ = &mut reader_task => { /* 读结束 */ }
        _ = &mut writer_task => { /* 写结束 */ }
    }

    Ok(())
}

#[allow(dead_code)]
async fn writer_task_inner(
    writer: &mut tokio::net::tcp::OwnedWriteHalf,
    json: &str,
) -> Result<(), std::io::Error> {
    writer.write_all(json.as_bytes()).await?;
    writer.write_all(b"\n").await?;
    writer.flush().await?;
    Ok(())
}
// ... existing code ...
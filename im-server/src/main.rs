// ... existing code ...
use im_sdk::message::ImMessage;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::broadcast;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let addr = "0.0.0.0:7082".to_string();
    let listener = TcpListener::bind(&addr).await?;
    println!("IM server listening on {}", addr);

    // 广播所有 IM 消息
    let (tx, _rx) = broadcast::channel::<ImMessage>(1000);
    let tx = Arc::new(tx);

    loop {
        let (stream, addr) = listener.accept().await?;
        println!("New client: {}", addr);

        let tx_clone = tx.clone();
        let rx = tx.subscribe();

        tokio::spawn(async move {
            if let Err(e) = handle_client(stream, tx_clone, rx).await {
                eprintln!("client error: {e:?}");
            }
        });
    }
}

async fn handle_client(
    stream: TcpStream,
    tx: Arc<broadcast::Sender<ImMessage>>,
    mut rx: broadcast::Receiver<ImMessage>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let (reader, mut writer) = stream.into_split();
    let mut reader = BufReader::new(reader);
    let mut line = String::new();

    // 读消息任务
    let tx_clone = tx.clone();
    // let mut reader_writer = writer.clone();
    let mut reader_task = tokio::spawn(async move {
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
    });

    tokio::select! {
        _ = &mut reader_task => { /* 读结束 */ }
        _ = &mut writer_task => { /* 写结束 */ }
    }

    Ok(())
}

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

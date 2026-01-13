// ... existing code ...
pub mod message;
use message::ImMessage;
use std::sync::Arc;
use thiserror::Error;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

use tokio::sync::Mutex;
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::TcpStream;



/// 客户端错误类型
#[derive(Debug, Error)]
pub enum ImClientError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serde error: {0}")]
    Serde(#[from] serde_json::Error),
}

/// 发送句柄：负责往服务器写 JSON 行
pub struct ImSender {
    writer: Arc<Mutex<OwnedWriteHalf>>,
}

impl ImSender {
    /// 发送一条消息（JSON + 换行）
    pub async fn send(&self, msg: &ImMessage) -> Result<(), ImClientError> {
        let json = serde_json::to_string(msg)?;
        let mut w = self.writer.lock().await;
        w.write_all(json.as_bytes()).await?;
        w.write_all(b"\n").await?;
        w.flush().await?;
        Ok(())
    }
}

/// 接收句柄：负责从服务器读 JSON 行
pub struct ImReceiver {
    reader: BufReader<OwnedReadHalf>,
}

impl ImReceiver {
    /// 持续接收消息，每收到一条调用 handler
    pub async fn recv_loop<F>(&mut self, mut handler: F) -> Result<(), ImClientError>
    where
        F: FnMut(ImMessage) + Send + 'static,
    {
        let mut line = String::new();
        loop {
            line.clear();
            let n = self.reader.read_line(&mut line).await?;
            if n == 0 {
                break; // 连接关闭
            }
            let msg: ImMessage = serde_json::from_str(line.trim_end())?;
            handler(msg);
        }
        Ok(())
    }

    /// 只收一条消息；返回 None 表示连接已关闭
    pub async fn recv_once(&mut self) -> Result<Option<ImMessage>, ImClientError> {
        let mut line = String::new();
        let n = self.reader.read_line(&mut line).await?;
        if n == 0 {
            return Ok(None);
        }
        let msg: ImMessage = serde_json::from_str(line.trim_end())?;
        Ok(Some(msg))
    }
}

/// 建立连接，返回 (发送者, 接收者)
pub async fn connect(addr: &str) -> Result<(ImSender, ImReceiver), ImClientError> {
    let stream = TcpStream::connect(addr).await?;
    let (read_half, write_half) = stream.into_split();

    let sender = ImSender {
        writer: Arc::new(Mutex::new(write_half)),
    };

    let receiver = ImReceiver {
        reader: BufReader::new(read_half),
    };

    Ok((sender, receiver))
}

#[cfg(test)]
mod tests {
    
    use crate::message::{ImMessage, MessageType};

    #[test]
    fn serialize_message() {
        let m = ImMessage {
            from: "a".into(),
            to: "b".into(),
            msg_type: MessageType::Text,
            content: "hi".into(),
            timestamp: 0,
        };

        let j = serde_json::to_string(&m).unwrap();
        let _m2: ImMessage = serde_json::from_str(&j).unwrap();
    }
}
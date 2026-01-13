// im-sdk/src/message.rs（我会在后面完整给出 lib.rs 的版本，这里先看结构）

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum MessageType {
    Text,
    Image,
    Video,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ImMessage {
    pub from: String,
    pub to: String,
    pub msg_type: MessageType,
    pub content: String, // 文本内容或资源 URL
    pub timestamp: i64,  // unix 时间戳（秒）
}

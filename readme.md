# 一个rust写的im项目
* `im-server` 使用tokio实现的im server，实现json交互数据，支持文本，图片，视频三种消息格式
* `im-client` 测试连接im-server发送消息 
* `im-sdk` 封装im协议等给安卓，ios，鸿蒙调用
  
## 本地调试
四、如何本地测试
在 workspace 根目录执行：
```bash
cd /Users/zouyuejian/my_software/rust_project/jamzou_im
cargo build
```
启动服务器：
```bash
cd im-server
cargo run
# 控制台应看到：IM server listening on 0.0.0.0:7000
```

启动一个简单的客户端测试（新建一个临时 bin 或用 cargo run --example，这里演示一个最简 test main，你可以放在别的项目里测试）：
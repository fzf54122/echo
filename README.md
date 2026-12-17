# 📡 Echo

**发出 `Hello World`，收到 `[SERVER] Echo: Hello World`。**

Echo 把 TCP 客户端和服务端放进同一个 Rust 命令行工具。打开两个终端，一个监听，另一个发送消息。对照两边的输出，就能看到连接建立、消息送达和服务端回传的过程。

[产品页](https://fzf54122.github.io/echo/) · [安装](#安装) · [使用方法](#使用方法) · [示例](#示例) · [作品集](https://fzf54122.github.io/)

## 功能特性

- **服务器模式**：监听指定主机和端口，接收客户端连接并返回带服务器标识的响应
- **客户端模式**：连接到指定服务器，发送 payload 并接收服务器响应
- **异步处理**：使用 Tokio 处理连接和消息收发

## 安装

确保已安装 Rust 和 Cargo，然后运行：

```bash
git clone https://github.com/fzf54122/echo.git
cd echo
cargo build --release
```

## 使用方法

### 启动服务器

```bash
# 默认监听 127.0.0.1:8080
cargo run -- server

# 指定主机和端口
cargo run -- server --host 0.0.0.0 --port 9000
```

### 客户端发送数据

```bash
# 连接到服务器并发送数据
cargo run -- client --ip 127.0.0.1 --port 8080 --payload "Hello Server!"
```

## 示例

1. 在一个终端启动服务器：
```bash
cargo run -- server
```

2. 在另一个终端发送数据：
```bash
cargo run -- client --ip 127.0.0.1 --port 8080 --payload "Hello World"
```

3. 服务器输出：
```
Server listening on 127.0.0.1:8080
Client connected from: 127.0.0.1:12345
Received from client: Hello World
```

4. 客户端输出：
```
Connecting to server at 127.0.0.1:8080
Connected to server!
Sent payload: Hello World
Server response: [SERVER] Echo: Hello World
```

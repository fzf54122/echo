# Rust Network CLI

一个基于Rust的TCP客户端-服务器CLI工具。

## 功能特性

- **服务器模式**: 监听指定主机和端口，接收客户端连接并返回带服务器标识的响应
- **客户端模式**: 连接到指定服务器，发送payload并接收服务器响应
- **异步处理**: 使用Tokio异步运行时，支持高并发

## 安装

确保已安装Rust和Cargo，然后运行：

```bash
cd rust-network-cli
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

# Rust Web 全栈开发教程【完结】（非原创，代码来自杨旭老师）

## 内容说明

这是 B 站 BV1RP4y1G7KF 这个视频前戏部分的代码，用 tokio::net 代替了 std::net

原视频地址：[Rust Web 全栈开发教程【完结】](https://www.bilibili.com/video/BV1RP4y1G7KF/)

## 项目结构

本项目采用 Cargo workspace 的方式组织代码，包含以下 crate：

- [http](crates/http): 核心 HTTP 协议实现，包括请求和响应的解析与构造
- [http_server](crates/http_server): 基于 [http](crates/http) crate 构建的 HTTP 服务器
- [tcp_server](crates/tcp_server): TCP 服务器实现
- [tcp_client](crates/tcp_client): TCP 客户端实现

## 功能特性

### HTTP Crate

- HTTP 请求解析 (GET, POST, DELETE, OPTION)
- HTTP 响应构造 (支持多种状态码)
- 自定义 HTTP 状态码说明（中英文对照）

### HTTP Server

- 静态文件服务（HTML, CSS, JS）
- RESTful API 接口
- 路由处理
- JSON 数据服务

### TCP Server & Client

- 基础 TCP 连接处理
- 异步网络通信

## 快速开始

### 环境要求

- Rust 1.75+
- Cargo

### 构建项目

```bash
# 克隆项目后进入目录
cd rust_web

# 构建整个 workspace
cargo build

# 或者单独构建某个 crate
cargo build -p http
cargo build -p http_server
cargo build -p tcp_server
cargo build -p tcp_client
```

### 运行服务

```bash
# 运行 HTTP 服务器
cargo run -p http_server

# 运行 TCP 服务器
cargo run -p tcp_server

# 运行 TCP 客户端
cargo run -p tcp_client
```

默认情况下，HTTP 服务器会在 `localhost:8080` 上运行。

## API 接口

HTTP 服务器提供以下 API 接口：

### 静态页面

- `GET /` - 主页
- `GET /health` - 健康检查页面
- `GET /{file}` - 获取其他静态资源（CSS, JS 等）

### Web 服务

- `GET /api/shopping/orders` - 获取订单列表（JSON 格式）

示例响应：

```json
[
  {"id": 1, "date": "2024-01-08", "status": "shipped"},
  {"id": 2, "date": "2021-04-23", "status": "shipped"},
  {"id": 4, "date": "2025-03-12", "status": "shipped"},
  {"id": 5, "date": "2020-11-05", "status": "shipped"}
]
```

## 目录结构

```
rust_web/
├── Cargo.toml                 # Workspace 配置
├── crates/
│   ├── http/                  # HTTP 协议实现
│   │   ├── src/
│   │   │   ├── http_request.rs # HTTP 请求处理
│   │   │   ├── http_response.rs # HTTP 响应处理
│   │   │   └── lib.rs
│   │   └── Cargo.toml
│   ├── http_server/           # HTTP 服务器
│   │   ├── data/              # 数据文件
│   │   ├── public/            # 静态资源文件
│   │   ├── src/
│   │   │   ├── handler.rs     # 请求处理器
│   │   │   ├── main.rs
│   │   │   ├── router.rs      # 路由器
│   │   │   └── server.rs      # 服务器主程序
│   │   └── Cargo.toml
│   ├── tcp_client/            # TCP 客户端
│   │   ├── src/
│   │   │   └── main.rs
│   │   └── Cargo.toml
│   └── tcp_server/            # TCP 服务器
│       ├── src/
│       │   └── main.rs
│       └── Cargo.toml
└── target/                    # 编译输出目录
```

## 技术栈

- [Rust](https://www.rust-lang.org/) - 系统编程语言
- [Tokio](https://tokio.rs/) - 异步运行时
- [Serde](https://serde.rs/) - 序列化框架（用于 JSON 处理）

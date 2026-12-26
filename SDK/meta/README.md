# EGLC · Elegant Geek Log Core

<p align="center"><img src="../assets/brand/eglc-icon-192.png" width="96" alt="EGLC logo"></p>

可嵌入宿主项目的纯 Rust 全能日志 SDK：结构化日志记录、分段存储、稀疏索引、查询、统计和 JSONL 导出；含同步/异步写入、健康计数、可选 panic 捕获与 `log` 桥接。不内置 MCP 服务、不带 Demo 或平台适配层。

## 给 AI

先读 `meta/AGENTS.md`，按其中读序读完。

## 给宿主

- 载体：`rust-crate`
- 能力表：`meta/AGENTS.md`
- Rust 入口：`Cargo.toml` / `src/lib.rs`
- 最小示例：`examples/minimal/`
- 身份：`meta/identity.json`
- 接入必问项：`docs/ADOPT.md`
- 架构与可靠性：`docs/ARCHITECTURE.md`
- 对接 MCP 的建议映射：`docs/MCP.md`
- 导出：由宿主指定 `.jsonl` 路径（`Core::export` / `export_new`），SDK 不内置文件名策略

## 版本

`0.17.0`

## 交付

发布集三件：`EG-eglc-Source-v<版本>.tar.gz`、`EG-eglc-CHANGELOG-v<版本>.md`、`EG-eglc-SHA256SUMS-v<版本>.txt`（无独立二进制产物）；发布目录用 `EG-eglc-*` 命名。

## 构建

```bash
bash scripts/ci.sh
cargo run --manifest-path examples/minimal/Cargo.toml
```

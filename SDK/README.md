# EGLC SDK · Elegant Geek Log Core

<p align="center"><img src="assets/brand/eglc-icon-192.png" width="112" alt="EGLC logo"></p>

> 本目录是 EGLC 的 Rust SDK 产物；仓库首页见 [../README.md](../README.md)，AI 接入技能见 [../skill/README.md](../skill/README.md)。

**EGLC** 是给 Rust 宿主用的嵌入式日志 SDK：**审计事件 + 诊断日志**双流、带 CRC32 的分段存储、游标分页查询、统计、JSONL 导出。纯 Rust、默认零依赖、`#![forbid(unsafe_code)]`。

只提供 Rust 接口：不内置 MCP 服务端、不带 Web Demo、不含平台适配层。界面、导出后的分享方式、是否对接 MCP，都由宿主自己决定。

## 特性

- **两条流，一种格式**：`event`（业务/审计动作）与 `diag`（开发诊断）写同一套分段文件，以 `kind` 区分；查询和导出可按流过滤。
- **崩溃安全**：每帧 CRC32；读取端在第一个损坏帧处停止，进程被杀只丢尾部未写完的帧。`install_panic_hook()` 把 panic 写进独立 crash 分段。
- **分段与保留策略**：`max_file_bytes`、`max_files`、`max_age_days`、`max_total_bytes` 四重约束，打开和轮转时自动裁剪。
- **查询**：按流、级别区间、时间、action 前缀、关键字、session 过滤；`oldest` 文件偏移游标 / `newest` `rev:` 游标稳定分页。
- **会话与成对操作**：`start_session` 让同线程后续记录自动带 `session`；`begin` 返回 `Op`，`finish` / `finish_with` / `fail` / drop 自动记录耗时。
- **导出**：固定命名 `<项目名>-<YYYYMMDD>-<HHMMSS>.jsonl`，同秒并发导出自动追加 `-2` 不覆盖；`export_bundle` 生成 support 目录；`Record::to_json_line()` / `Page::to_jsonl()` 提供同编码的内存文本。
- **隐私**：`filter_fields` key 白名单；`diag_error` 只记 `error_reason` 稳定分类，不复制可能含敏感信息的错误消息。
- **同步 / 异步写入**：`queue_capacity = 0` 默认同步（审计不丢）；设为正数启用有界队列，队列满返回 `WouldBlock`，并用 `health()` 看排队、丢弃、写失败。
- **只读入口**：`eglc::query` / `eglc::export` / `eglc::collect_stats` 让外部进程直接读日志目录，不创建 Writer、不触发 retention。
- **可选 `log` 门面**：feature `log-bridge` + `install_log_bridge()`，第三方 crate 的 `log::info!` 等宏流入 EGLC 诊断流。
- **方便对接 MCP**：每个能力都是独立 Rust 接口；宿主可以自行包成 MCP 工具（映射表见 [docs/MCP.md](docs/MCP.md)）。

## 安装

```toml
[dependencies]
eglc = { path = "vendor/EGLC/SDK" }
# 或：eglc = { git = "https://github.com/ElegantGeek/eglc", branch = "main", package = "eglc" }
# 可选：eglc = { path = "vendor/EGLC/SDK", features = ["log-bridge"] }
```

默认只依赖 `std`；`log-bridge` 额外引入 `log ^0.4`。

## 快速开始

```rust
use eglc::{Config, Core, Phase, Query};

let core = Core::open(Config {
    dir: "logs".into(),        // 宿主决定日志目录
    app_id: "my_app".into(),   // 宿主项目名，导出文件名用它，不要写 EGLC
    app_version: env!("CARGO_PKG_VERSION").into(),
    ..Config::default()
})?;
core.install_panic_hook();     // 可选：panic 走独立 crash writer
core.event("app.start", Phase::Start, "cold start", r#"{"version":"0.16.0"}"#)?;

let (path, count) = core.export_default(&Query::default(), "my_app")?;
println!("{count} records -> {}", path.display());
# Ok::<(), std::io::Error>(())
```

导出文件在 `<Config.dir>/exports/<项目名>-<YYYYMMDD>-<HHMMSS>.jsonl`，是 JSON Lines（每行一个 JSON 对象），不是 TXT。

## 配置（`Config` 默认值）

| 字段 | 默认 | 说明 |
|---|---|---|
| `dir` | `logs` | `.lgc` 分段所在目录，`open` 时创建 |
| `app_id` | `app` | 项目名，参与文件名清洗，保持稳定 |
| `app_version` | `unknown` | 只进入 support 环境报告 |
| `process_tag` | `main` | 区分同项目多进程（`main`、`push`…） |
| `max_file_bytes` | 8 MiB | 单分段轮转阈值 |
| `max_files` | 8 | 保留分段数 |
| `max_age_days` | 0（关闭） | 按天清理 |
| `max_total_bytes` | 64 MiB（0 关闭） | 目录总字节预算 |
| `fsync` | `FsyncPolicy::Batched` | `Never` / `Batched`（≤500ms）/ `Always` |
| `min_diag_level` | `Info` | 低于此级别的 diag 直接丢弃 |
| `enable_event` / `enable_diag` | `true` / `true` | 流总开关（审计-only 模式） |
| `console` | `false` | 镜像到 stderr，联调期使用 |
| `tz_offset_min` | `480` | 导出文件名使用的本地时区偏移 |
| `queue_capacity` | `0` | 0=同步；>0=有界异步队列 |

## 接口一览

| 能力 | 入口 |
|---|---|
| open | `eglc::Core::open` |
| event | `eglc::Core::event` / `event_at` |
| begin | `eglc::Core::begin`（返回 `Op`：`finish` / `finish_with` / `fail` / drop 自动 `end`） |
| diag | `eglc::Core::diag` / `diag_at` / `diag_error` |
| query | `eglc::Core::query`；只读进程 `eglc::query(dir, &q)` |
| export | `eglc::Core::export_default` / `export_named` / `export`；只读进程 `eglc::export(dir, &q, path)` |
| stats | `eglc::Core::stats` / `eglc::Core::health`；只读进程 `eglc::collect_stats(dir, 0)` |
| session | `eglc::Core::start_session` / `current_session` |
| support | `eglc::Core::export_bundle` / `environment` |
| clear / flush | `eglc::Core::clear` / `eglc::Core::flush` |
| panic / log | `install_panic_hook`；feature `log-bridge` + `install_log_bridge` |
| 编码与命名 | `Record::to_json_line()`、`Page::to_json()` / `Page::to_jsonl()`、`export_file_name`、`sanitize_project` |
| 隐私与错误 | `filter_fields`、`error_reason` |

完整签名、字段与语义见 [docs/API.md](docs/API.md)。

## 对接到 MCP（宿主自己做）

EGLC 不提供 MCP 服务端、二进制或 feature。日志写出、查询、导出、统计每个都是普通 Rust 接口，宿主（或宿主自己起的只读本地进程）可以把它们直接包成自己的 MCP 工具：

| 常见 MCP 工具 | 直接用 EGLC 的接口 |
|---|---|
| 现场诊断 triage | `query(Order::NewestFirst)` 取最新 fatal/error + `stats()` + `health()` |
| 查询 query_logs | `query(&Query)`，筛选字段与 `next_cursor` 一一透传；`Page::to_json()` 直接可返回 |
| 会话列表 sessions | `query` 后按 `Record.session` 聚合 |
| 统计 stats | `stats()` |
| 分享 share_logs | `query(...)` + `Page::to_jsonl()`（内存 JSONL 文本），或 `export_default()` 落盘 |

细节、只读进程注意事项与字段对应见 [docs/MCP.md](docs/MCP.md)。

## 示例

每个示例都是独立小 crate，通过 `path = "../.."` 依赖本目录的 SDK crate：

```bash
cargo run --manifest-path examples/minimal/Cargo.toml          # 最小宿主
cargo run --manifest-path examples/audit_trail/Cargo.toml      # 全流程
cargo run --manifest-path examples/log_bridge/Cargo.toml       # log 门面
cargo run --manifest-path examples/readonly_reader/Cargo.toml  # 只读进程
```

说明见 [examples/README.md](examples/README.md)。

## 文档

| 文档 | 内容 |
|---|---|
| [docs/API.md](docs/API.md) | 全部公开符号、字段、默认值与语义 |
| [docs/ADOPT.md](docs/ADOPT.md) | 把 EGLC 接进宿主项目的必问项、分层与验收 |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | 模块结构、写入/读取路径、可靠性保证 |
| [docs/EVENT_SCHEMA.md](docs/EVENT_SCHEMA.md) | event / diag 命名、fields、session 规范 |
| [docs/FORMAT.md](docs/FORMAT.md) | `.lgc` 分段、帧格式、CRC、恢复与清理 |
| [docs/EXPORT.md](docs/EXPORT.md) | JSONL 导出命名与规则 |
| [docs/MCP.md](docs/MCP.md) | 宿主自建 MCP 时的接口映射建议 |
| [schema/eglc-log.schema.json](schema/eglc-log.schema.json) | JSONL 记录 JSON Schema |
| [meta/CHANGELOG.md](meta/CHANGELOG.md) | 版本历史 |
| [meta/AGENTS.md](meta/AGENTS.md) | 给 AI 的接入读序入口 |

## 开发与验证

在 `SDK/` 目录执行：

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo test --all-features
cargo doc --no-deps --all-features
```

一键门禁：在仓库根执行 `bash SDK/scripts/ci.sh`，或在 `SDK/` 下执行 `bash scripts/ci.sh`（fmt、clippy `-D warnings`、默认与全特性测试、跑全部示例、`cargo doc`）。

## 平台与兼容

纯 Rust 库（edition 2021），无平台相关代码：只要宿主能编译 Rust，就能嵌入。默认无第三方依赖；可选 `log-bridge` 依赖 `log 0.4`。不引入异步运行时，不依赖 serde。

## 版本与发布

- 当前版本：`0.16.0`
- 产物 / 下载：<https://github.com/ElegantGeek/eglc/releases>

## 许可

MIT License，见 [LICENSE](LICENSE)。作者 Elegant Geek（elegantgeek.cn）；仓库 <https://github.com/ElegantGeek/eglc>。

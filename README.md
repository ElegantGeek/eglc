# EGLC · Elegant Geek Log Core

<p align="center"><img src="assets/brand/eglc-icon-192.png" width="112" alt="EGLC logo"></p>

**EGLC** 是一个可嵌入宿主项目的纯 Rust 日志库：审计事件 + 诊断日志、分段存储、查询、统计和 JSONL 导出。核心提供线程本地会话、隐私字段白名单、健康计数、独立崩溃写入，以及可选的异步写入队列。

EGLC 只提供 Rust 接口。它不内置 MCP 服务、不带 Web Demo、不含平台适配层；界面、导出后的分享方式、是否接 MCP，都由宿主自己决定。

## 给 AI

先读 `index.json`，再读 `meta/AGENTS.md`；接入必问项在 `docs/ADOPT.md`，最小示例在 `examples/minimal/`，把接口对接到 MCP 的建议映射在 `docs/MCP.md`。

## 快速开始

```toml
[dependencies]
eglc = { path = "vendor/EGLC" }
```

```rust
use eglc::{Config, Core, Phase, Query};

let core = Core::open(Config {
    dir: "logs".into(),
    app_id: "my_app".into(),
    ..Config::default()
})?;
core.event("app.start", Phase::Start, "cold start", r#"{"version":"0.14.4"}"#)?;
let (path, count) = core.export_default(&Query::default(), "MyApp")?;
println!("{count} records -> {}", path.display());
# Ok::<(), std::io::Error>(())
```

导出文件是 JSON 日志：`logs/exports/<项目名>-<YYYYMMDD>-<HHMMSS>.jsonl`（JSON Lines，每行一个 JSON 对象，不是 TXT）。
项目名由宿主传入，不能写死 `EGLC`；同一秒重复导出会追加 `-2`，不覆盖（并发导出同样不会互相覆盖）。

`Config.queue_capacity` 默认 `0`（同步写入，审计事件不会被队列静默丢弃）。需要把磁盘 I/O 移出 UI 线程时设置正数，并用 `Core::health()` 查看队列深度、丢弃和写失败。

## 能力

| 能力 | 入口 |
|---|---|
| open | `eglc::Core::open` |
| event | `eglc::Core::event` / `event_at` |
| begin | `eglc::Core::begin`（返回 `Op`） |
| diag | `eglc::Core::diag` / `diag_error` |
| query | `eglc::Core::query`（只读外部读取用 `eglc::query(dir, &q)`） |
| export | `eglc::Core::export_default` / `export_named` / `export(&q, path)`；只读外部读取用 `eglc::export(dir, &q, path)` |
| stats | `eglc::Core::stats` / `eglc::Core::health`；只读外部读取用 `eglc::collect_stats(dir, 0)` |
| session | `eglc::Core::start_session` |
| support | `eglc::Core::export_bundle` |
| clear | `eglc::Core::clear` |
| panic / log | `install_panic_hook`；feature `log-bridge` + `install_log_bridge` |
| 记录编码 | `Record::to_json_line()`、`Page::to_json()` / `Page::to_jsonl()`（与导出相同的 JSON 编码） |

## 对接到 MCP（宿主自己做）

EGLC 不提供 MCP 服务端、二进制或 feature。日志的写出、查询、导出、统计每个都是一个普通 Rust 接口，宿主（或宿主自己起的一个本地小进程）可以把它们直接包成自己的 MCP 工具：

| 常见的 MCP 工具 | 直接用 EGLC 的接口 |
|---|---|
| 现场诊断 triage | `query(Order::NewestFirst)` 取最新 fatal/error + `stats()` + `health()` |
| 查询 query_logs | `query(&Query)`，`Query` 的字段与 `next_cursor` 一一透传；`Page::to_json()` 直接可返回 |
| 会话列表 sessions | `query` 后按 `Record.session` 聚合 |
| 统计 stats | `stats()` |
| 分享 share_logs | `query(...)` + `Page::to_jsonl()`（内存 JSONL 文本），或 `export_default()` 落盘、`export(dir, &q, path)` |

细节、只读进程注意事项与字段对应见 `docs/MCP.md`。

## 构建

```bash
cargo build
cargo test
cargo run --manifest-path examples/minimal/Cargo.toml
egcs check .
```

## 目录

```text
index.json             根资源地图
Cargo.toml             Rust crate 与版本源
src/                   组件实现
meta/                 AGENTS、README、清单、版本、许可证
docs/                 API、接入、MCP 对接建议、事件规范、格式
examples/minimal/     最小宿主
schema/               JSONL 记录 Schema
assets/brand/         README / 开源仓库图标
```

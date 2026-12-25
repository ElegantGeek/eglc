# EGLC · Elegant Geek Log Core

<p align="center"><img src="SDK/assets/brand/eglc-icon-192.png" width="112" alt="EGLC logo"></p>

**EGLC** 是面向 Rust 宿主的纯 Rust 嵌入式日志 SDK：`event`（审计事件）+ `diag`（诊断日志）双流、分段存储、游标查询、统计与 JSONL 导出。仓库同时提供配套的 `eglc` skill，作为 SDK 的使用器——通过 skill 在 AI 工作模式下完成 EGLC 的接入、使用与维护。

## 功能

- **双流记录**：审计事实走 `event(action, Phase, message, fields)`，开发诊断走 `diag` / `diag_error`，两条流分开存储、互不混流。
- **成对操作与会话**：`begin(action, fields)` 取 `Op`，用 `finish_with` / `fail` 收尾（drop 自动写 `end`）；`start_session("label")` 做会话归组。
- **分段存储与保留策略**：按 `max_files` / `max_total_bytes` / `max_age_days` 轮转与清理；`queue_capacity = 0` 同步写，> 0 走异步队列（队列满返回 `WouldBlock` 并计入 `health().dropped`）。
- **查询、统计与导出**：游标分页查询（`OldestFirst` / `NewestFirst`）、条件过滤、`stats()` 诊断统计、JSONL `export` / `export_default`、`export_bundle` 支持包、`clear(before_ns)` 清理。
- **外部只读**：`eglc::query` / `eglc::export` / `eglc::collect_stats` 供外部进程只读访问（不调用 `Core::open`）。
- **零依赖、可审计**：默认零依赖，`#![forbid(unsafe_code)]`；支持 `log` 桥（`log-bridge` feature）与宿主自建 MCP 对接（SDK 不内置 MCP）。
- **配套 skill**：`skill/eglc/SKILL.md` 覆盖接入线 1–9 步与维护线 M1–M4，是把 EGLC 接进宿主项目的主要使用入口。

## 技术栈与目录

- **语言 / 构建**：Rust（edition 2021），Cargo workspace（成员：`SDK` 与 `SDK/components/*`）；skill 为单文件 Markdown 技能（EGS 规范）。
- **依赖**：默认零第三方依赖；宿主项目为 Rust。

```text
.
├── README.md              # 仓库首页（两产物共用，本文件）
├── LICENSE                # MIT
├── Cargo.toml             # Cargo workspace（成员：SDK 与 SDK/components/*）
├── SDK/                   # EGLC SDK（对外 crate: eglc）
│   ├── README.md          # SDK 详细说明
│   ├── Cargo.toml         # 对外门面 crate: eglc
│   ├── src/               # 门面 lib.rs（公开 API re-export）与 tests/
│   ├── components/        # 组件 crate（core/model/format/storage/query/export 等 13 个）
│   ├── examples/ docs/ schema/ meta/ scripts/ assets/
│   └── LICENSE
├── skill/                 # EGLC skill（SDK 的使用器）
│   ├── README.md
│   └── eglc/SKILL.md
└── releases/              # GitHub Release 产物副本（0.16.0 起）
```

## 构建、运行与测试

在仓库根执行：

```bash
cargo test                  # 通过根 workspace 测试 SDK
bash SDK/scripts/ci.sh      # 完整门禁：fmt、clippy、默认/全特性测试、示例、doc
```

示例位于 `SDK/examples/`：`minimal`、`audit_trail`、`log_bridge`、`readonly_reader`。

## 使用

- **通过 skill 接入（推荐）**：先读 [skill/README.md](skill/README.md)，技能入口 [skill/eglc/SKILL.md](skill/eglc/SKILL.md)。把 `skill/eglc/` 放进客户端用户技能目录，或让 AI 直接读取该文件，按 1–9 步接入宿主项目。
- **在宿主项目中直接依赖 SDK**：宿主 `Cargo.toml` 添加 `eglc = { path = "<EGLC 仓库>/SDK" }` 或 `eglc = { git = "https://github.com/ElegantGeek/eglc", branch = "main", package = "eglc" }`。接口、配置、示例与事件 schema 见 [SDK/README.md](SDK/README.md) 与 [SDK/docs/API.md](SDK/docs/API.md)。

## 版本与发布

- 当前版本：SDK `0.16.0`、skill `0.16.4`（SDK 与 skill 按各自版本线独立迭代；skill 0.16.4 适配 SDK 0.16.0）
- GitHub Releases：<https://github.com/ElegantGeek/eglc/releases>
- 仓库内产物镜像：[releases/0.16.0/](releases/0.16.0/)（入口见 [releases/README.md](releases/README.md)）

## 许可

MIT License，见 [LICENSE](LICENSE)。作者 Elegant Geek（elegantgeek.cn）。
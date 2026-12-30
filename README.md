# EGLC · Elegant Geek Log Core

<p align="center"><img src="SDK/assets/brand/eglc-icon-192.png" width="112" alt="EGLC logo"></p>

**EGLC** 是面向 Rust 宿主的纯 Rust 嵌入式日志 SDK：结构化记录（级别、target、message、JSON 字段、源位置、线程）、带 CRC32 的分段存储、稀疏索引、游标查询、统计与 JSONL 导出。仓库同时提供配套的 `eglc` skill 作为 SDK 的使用器，以及零依赖维护 CLI `eglc-dev` 负责版本/文档/技能副本的一致性与门禁检查。

## 功能

- **结构化日志记录**：`log(level, target, message, fields)` 与 `trace` / `debug` / `info` / `warn` / `error` / `fatal` 便捷方法；`fields` 是调用方传入的 JSON 对象字符串，自动记录源文件、行号与线程号。
- **分段存储与保留策略**：按 `max_file_bytes` / `max_files` / `max_total_bytes` / `max_age_days` 轮转与裁剪；`.lgc` 帧带 CRC32，损坏尾部自动停止读取；`.idx` 稀疏索引加速倒序查询。
- **查询、统计与导出**：游标分页（`OldestFirst` / `NewestFirst`）、级别/时间/target 前缀/关键字过滤、`stats()`、JSONL 流式 `export`、原子占名 `export_new`、`clear(before_ns)`。
- **写入模式**：`queue_capacity = 0` 默认同步写；大于 0 启用有界异步队列与 `health()` 计数。
- **外部只读**：`eglc::query` / `eglc::export` / `eglc::collect_stats` 供外部进程只读访问（不调用 `Core::open`）。
- **零依赖、可审计**：默认零依赖，`#![forbid(unsafe_code)]`；可选 `log-bridge`（`log` 宏桥接）与 `panic-hook`（崩溃安全 panic 记录）。不内置 MCP 服务端。
- **配套 skill**：`skill/eglc/SKILL.md` 覆盖接入线 1–9 步与维护线 M1–M4，是把 EGLC 接进宿主项目的主要使用入口。
- **维护 CLI**：`tools/eglc-dev/eglc-dev` 提供 `info` / `check [--ci]` / `sync-skill`，把版本、文档、锁文件、技能副本与门禁的固定检查程序化。

## 技术栈与目录

- **语言 / 构建**：Rust（edition 2021），Cargo workspace（成员：`SDK` 与 `SDK/components/*`）；skill 为单文件 Markdown 技能（EGS 规范）；维护 CLI 为 Python 3.11+ 标准库单文件脚本。
- **依赖**：默认零第三方依赖；可选 feature 才引入 `log ^0.4`。

```text
.
├── README.md              # 仓库首页（SDK / skill / CLI 共用，本文件）
├── LICENSE                # MIT
├── Cargo.toml             # Cargo workspace（成员：SDK 与 SDK/components/*）
├── SDK/                   # EGLC SDK（对外 crate: eglc）
│   ├── README.md          # SDK 详细说明
│   ├── Cargo.toml         # 对外门面 crate: eglc
│   ├── src/               # 门面 lib.rs（公开 API re-export）
│   ├── components/        # 组件 crate：eglc-core / eglc-storage / eglc-query / eglc-export
│   ├── tests/ examples/ docs/ schema/ meta/ scripts/ assets/
│   └── LICENSE
├── skill/                 # EGLC skill（SDK 的使用器）
│   ├── README.md
│   └── eglc/SKILL.md
├── tools/eglc-dev/        # 维护 CLI（info / check / sync-skill）
└── releases/              # GitHub Release 产物副本（0.16.0 起）
```

## 构建、运行与测试

在仓库根执行：

```bash
cargo test                  # 通过根 workspace 测试 SDK
bash SDK/scripts/ci.sh      # 完整门禁：fmt、clippy、默认/全特性测试、示例、doc
```

示例位于 `SDK/examples/`：`minimal`、`full_flow`、`log_bridge`、`readonly_reader`。

## 维护 CLI：`eglc-dev`

```bash
ln -sf "$PWD/tools/eglc-dev/eglc-dev" ~/.local/bin/eglc-dev
eglc-dev info                 # 当前 SDK / skill / CLI / releases 摘要
eglc-dev check                # 版本、文档、锁文件、组件、技能副本、egs-lint
eglc-dev check --ci           # 追加运行 SDK/scripts/ci.sh 全套门禁
eglc-dev sync-skill           # 同步仓库 SKILL.md 到本地用户技能副本
```

说明见 [tools/eglc-dev/README.md](tools/eglc-dev/README.md)。

## 使用

- **通过 skill 接入（推荐）**：先读 [skill/README.md](skill/README.md)，技能入口 [skill/eglc/SKILL.md](skill/eglc/SKILL.md)。把 `skill/eglc/` 放进客户端用户技能目录，或让 AI 直接读取该文件，按 1–9 步接入宿主项目。
- **在宿主项目中直接依赖 SDK**：宿主 `Cargo.toml` 添加 `eglc = { path = "<EGLC 仓库>/SDK" }` 或 `eglc = { git = "https://github.com/ElegantGeek/eglc", branch = "main", package = "eglc" }`。接口、配置与示例见 [SDK/README.md](SDK/README.md) 与 [SDK/docs/API.md](SDK/docs/API.md)。

## 版本与发布

- 当前版本：SDK `0.17.1`、skill `0.19.1`、CLI `1.0.2`（SDK 与 skill 按各自版本线独立迭代；skill 0.19.1 适配 SDK 0.17.1）
- GitHub Releases：<https://github.com/ElegantGeek/eglc/releases>
- 仓库内产物镜像：[releases/README.md](releases/README.md)（当前已发布 SDK 0.17.0 / skill 0.18.2 与历史版本）

## 许可

MIT License，见 [LICENSE](LICENSE)。作者 Elegant Geek（elegantgeek.cn）。

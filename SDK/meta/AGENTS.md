# EGLC · AI 接入入口

**Elegant Geek Log Core（EGLC）** 是一个可嵌入宿主项目的 Rust 日志 SDK。
按本文件读序进资源。

## 读序

1. `meta/AGENTS.md`（本文件）
2. `meta/identity.json`
3. `meta/README.md`
4. `docs/API.md`
5. `docs/ADOPT.md`
6. `docs/ARCHITECTURE.md`
7. `docs/MCP.md`（宿主自行对接 MCP 的建议映射）
8. `docs/LOGGING.md`
9. `docs/FORMAT.md`
10. `schema/eglc-log.schema.json`
11. `Cargo.toml`
12. `src/lib.rs`（对外门面）与 `components/*/src/lib.rs`（组件实现）
13. `examples/README.md`（minimal / full_flow / log_bridge / readonly_reader）

## 职责

- 载体：`rust-crate`；本目录（`SDK/`）的 `Cargo.toml` + `src/lib.rs` 是对外门面 `eglc`，实现拆在 `components/` 下的 4 个组件 crate 中；只提供 Rust 库接口，仓库根是双产物布局（`SDK/` + `skill/`）。
- 提供：通用结构化日志写入、分段存储、查询、统计与 JSONL 导出。
- 交给宿主：`Config.dir`、`app_id`、进程标签、保留策略与导出路径由宿主决定；App 生命周期、界面、业务字段使用、分享方式由宿主管理。
- 不提供：MCP 服务端/二进制、Web Demo、平台适配层；宿主需要 MCP 时自己把 Rust 接口包成 MCP 工具（见 `docs/MCP.md`）。

## 能力

| 能力 | 入口 | 说明 |
|---|---|---|
| open | `eglc::Core::open` | 按宿主配置打开核心，含同步/异步写入选择 |
| log | `eglc::Core::log` / `trace` / `debug` / `info` / `warn` / `error` / `fatal` | 写结构化日志，自动带源位置与线程；`fields` 为 JSON 对象字符串 |
| query | `eglc::Core::query` | 游标分页查询，可按级别/时间/target 前缀/关键字过滤 |
| export | `eglc::Core::export` / `eglc::export` / `eglc::export_new` | 按宿主指定路径导出 JSONL；`export_new` 原子占名 |
| stats | `eglc::Core::stats` | 记录数、分段、丢弃数；`health` 给出队列与写失败 |
| clear | `eglc::Core::clear` | 按时间清理分段 |

## 铁律

- 逻辑只在 `SDK/src/`（门面）与 `SDK/components/*/src/`（组件）；示例只转调组件入口。
- 一个宿主进程一个 `Core`，跨线程 `Clone` 共享；需要全局 logger 或 panic 捕获时，由宿主显式启用 feature `log-bridge`/`panic-hook` 并调用对应安装方法。
- `queue_capacity = 0` 为默认同步写入；大于 0 才启用有界异步队列，队列满时写入返回 `WouldBlock` 并按 `health().dropped` 计数。日志不应在不知情时丢。
- `fields` 必须是 JSON 对象字符串；SDK 不做字段裁剪、脱敏或错误分类，敏感内容由宿主在调用前避免写入。
- 导出只用 JSON Lines，扩展名固定 `.jsonl`；导出路径由宿主指定，SDK 不内置命名策略。`.txt` 仅用于发布校验单等非日志文件。
- 帧格式为 LGC1 v2，payload 前缀第四个 `u16` 为保留字段并写 0；读取器兼容 v1 与 0.16 的旧 v2 帧。不要绕过 `Writer` 直接写 `.lgc`。
- `SDK/Cargo.toml`（门面）与 `SDK/components/*/Cargo.toml`（组件，统一版本号）是版本源；改版本时同步锁文件、`meta/VERSION`、`meta/CHANGELOG.md` 与仓库根 README 的 SDK 版本标注；SDK 与 skill 版本线独立，不要求同号。
- 不内置 MCP：对接 MCP 由宿主自行完成，核心只提供 `query` / `stats` / `export` / `Record::to_json_line` / `Page::to_jsonl` 等接口（映射见 `docs/MCP.md`）。
- 品牌名 `EGLC` 只用于仓库展示与分段文件名前缀，业务日志 target 与导出路径由宿主决定。

## 验收

- `bash scripts/ci.sh` 全部通过：fmt、clippy `-D warnings`、默认与全特性测试、全部示例、`cargo doc`。
- `cargo run --manifest-path examples/minimal/Cargo.toml` 能输出导出记录数与路径。
- 干净宿主项目只复制本组件目录，加 path dependency 后能编译、写入、查询并导出。
- 按 `docs/ADOPT.md` 的必问项，AI 能问全宿主名、日志目录、最低级别与是否启用异步。

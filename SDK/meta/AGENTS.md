# EGLC · AI 接入入口

**Elegant Geek Log Core（EGLC）** 是一个可嵌入宿主项目的 Rust 日志组件。
按本文件读序进资源。

## 读序

1. `meta/AGENTS.md`（本文件）
2. `meta/identity.json`
3. `meta/README.md`
4. `docs/API.md`
5. `docs/ADOPT.md`
6. `docs/ARCHITECTURE.md`
7. `docs/MCP.md`（宿主自行对接 MCP 的建议映射）
8. `docs/EVENT_SCHEMA.md`
9. `docs/FORMAT.md`
10. `schema/eglc-log.schema.json`
11. `Cargo.toml`
12. `src/lib.rs`（对外门面）与 `components/*/src/lib.rs`（组件实现）
13. `examples/README.md`（minimal / audit_trail / log_bridge / readonly_reader）

## 职责

- 载体：`rust-crate`；本目录（`SDK/`）的 `Cargo.toml` + `src/lib.rs` 是对外门面 `eglc`，实现拆在 `components/` 下的 13 个组件 crate 中；只提供 Rust 库接口，仓库根是双产物布局（`SDK/` + `skill/`）。
- 提供：审计事件与诊断日志的写入、分段存储、查询、统计与 JSONL 导出。
- 交给宿主：`Config.dir`、`app_id`、进程标签、保留策略与导出目录由宿主决定；App 生命周期、界面、分享方式由宿主管理。
- 不提供：MCP 服务端/二进制、Web Demo、平台适配层；宿主需要 MCP 时自己把 Rust 接口包成 MCP 工具（见 `docs/MCP.md`）。

## 能力

| 能力 | 入口 | 说明 |
|---|---|---|
| open | `eglc::Core::open` | 按宿主配置打开核心，含同步/异步写入选择 |
| event | `eglc::Core::event` | 写审计事件，自动带当前线程会话 |
| begin | `eglc::Core::begin` | 开始成对操作，返回 `Op`，继承会话 |
| diag | `eglc::Core::diag` | 写诊断日志；`diag_error` 只记稳定错误分类 |
| query | `eglc::Core::query` | 游标分页查询，可按 `session` 过滤 |
| export | `eglc::Core::export_default` | 按宿主项目名导出 JSONL；`export_bundle` 生成 support 目录 |
| stats | `eglc::Core::stats` | 记录数、分段、丢弃数；`health` 给出队列与写失败 |
| clear | `eglc::Core::clear` | 按时间清理分段 |

## 铁律

- 逻辑只在 `SDK/src/`（门面）与 `SDK/components/*/src/`（组件）；示例只转调组件入口。
- 一个宿主进程一个 `Core`，跨线程 `Clone` 共享；需要全局 logger 或 panic 捕获时，由宿主显式调用 `install_panic_hook` 或接入 `log` feature。
- `queue_capacity = 0` 为默认同步写入；大于 0 才启用有界异步队列，队列满时写入返回 `WouldBlock` 并按 `health().dropped` 计数。审计事件不应在不知情时丢。
- `Session` 是线程本地守卫，不能跨线程移动；`start_session` 后同一线程的 event/diag 自动带 `session`。
- `event` 写业务/审计事实，`diag` 写开发诊断，不混流。
- `fields` 必须是 JSON 对象；不写 token、密码、手机号、证件号、cookie 或精确位置。
- 导出只用 JSON Lines，扩展名固定 `.jsonl`；文件名由宿主项目名生成：`<项目名>-<YYYYMMDD>-<HHMMSS>.jsonl`。项目名不能写 `EGLC`；`.txt` 只用于校验单和 support 元数据。
- `export_default` / `export_named` 返回实际路径，宿主 UI 显示该路径；同一秒冲突自动追加 `-2`。`export_bundle` 的目录不是 zip，宿主自行压缩。
- 帧格式为 v2，session 存在 payload 第四段；读取器兼容 v1。不要绕过 `Writer` 直接写 `.lgc`。
- 字段白名单用 `eglc::privacy::filter_fields`；错误诊断用 `Core::diag_error`，不要写错误消息。
- `SDK/Cargo.toml`（门面）与 `SDK/components/*/Cargo.toml`（组件，统一版本号）是版本源；改版本时同步锁文件、`meta/VERSION`、`meta/CHANGELOG.md` 与仓库根 README 的 SDK 版本标注；SDK 与 skill 版本线独立，不要求同号。
- 不内置 MCP：对接 MCP 由宿主自行完成，核心只提供 `query` / `stats` / `export` / `Record::to_json_line` / `Page::to_jsonl` 等接口（映射见 `docs/MCP.md`）。
- 品牌名 `EGLC` 与图标用于仓库展示；导出文件名使用宿主项目名。
- 发布集三件：`EG-eglc-Source-v<版本>.tar.gz`、`EG-eglc-CHANGELOG-v<版本>.md`、`EG-eglc-SHA256SUMS-v<版本>.txt`（无独立二进制产物）。

## 验收

- `bash scripts/ci.sh` 全部通过：fmt、clippy `-D warnings`、默认与全特性测试、全部示例、`cargo doc`。
- 组件根 `cargo fmt --all -- --check`、`cargo clippy --all-targets --all-features -- -D warnings`、`cargo test`、`cargo test --all-features`、`cargo doc --no-deps --all-features` 全部通过。
- `cargo run --manifest-path examples/minimal/Cargo.toml` 能输出导出路径。
- 外部宿主以 path dependency 跑 `cargo test`，覆盖 session、异步 flush、support bundle 与 panic 收尾。
- 按仓库根发布规则（双产物 EGR 流程）打源码包并生成 `SHA256SUMS`，逐件校验通过。
- 干净宿主项目只复制本组件目录，加 path dependency 后能编译并导出。
- 按 `docs/ADOPT.md` 的必问项，AI 能问全宿主名、日志目录与版本。

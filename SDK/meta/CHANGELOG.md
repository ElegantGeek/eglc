# EGLC SDK 变更记录

## 0.17.1

- `Query` `OldestFirst` 分页：末页 `next_cursor` 现在返回 `None`，与 `NewestFirst` 一致；只有当 `has_more = true` 时才返回游标。
- `Core::clear(before_ns)`：按纳秒边界精确判断分段起始时间，修复非整毫秒边界下旧分段不会被清理的偏差。
- SDK crate 标记 `publish = false`，与组件 crate 和 GitHub Release 发布方式一致。

## 0.17.0

精简为通用 Rust 日志 SDK（breaking）：

- 组件从 13 个精简为 4 个组件（`eglc-core` / `eglc-storage` / `eglc-query` / `eglc-export`）+ `eglc` 门面；合并存储引擎，删除独立 privacy/crash 组件。
- 记录模型统一为 `Record { seq, ts_ns, level, target, message, fields, file, line, thread_id }`，移除 `Kind` / `Phase` / `Session` / `Op` / `duration_ns`。
- API 收敛为 `Core::log` 与 `trace`/`debug`/`info`/`warn`/`error`/`fatal`；`Config.min_level`；`Query.target_prefix`。
- 移除 `SupportBundle` / `export_bundle` / `environment`、固定导出命名与项目名清洗、`filter_fields` / `error_reason`、`export_default` / `export_named`。
- 导出路径由宿主指定：`export`（创建/截断）与 `export_new`（`create_new` 原子占名）。
- panic 捕获拆为可选 feature `panic-hook`，实现内聚在 `eglc-core`；`log-bridge` 继续保留为可选 feature。
- 保留旧 `.lgc` 分段读取兼容（v1 与 0.16 的 v2 帧会跳过旧 session 字节）。

## [0.16.0] - 2026-12-21

EGLC 0.16.0：仓库重组为 SDK + skill 双产物布局，版本统一到 0.16.0；SDK 运行时代码行为不变。

### Changed

- 仓库根改为双产物结构：`SDK/` 存放 Rust SDK 全部源码、文档、示例、schema、脚本与元数据；`skill/` 预留给 EGLC 技能产物；根 `README.md` 改为仓库首页并指向 `skill/README.md` 与 `SDK/README.md`。
- 根 `Cargo.toml` 改为 Cargo workspace（成员 `SDK`），host 可使用仓库根进行 git 依赖，示例继续以 `path = "../.."` 依赖 SDK crate。
- 版本号 0.15.2 → 0.16.0：同步 `Cargo.toml`、`Cargo.lock`、`meta/VERSION`、`README.md`、`docs/API.md`、示例清单与锁文件；SDK 与 skill 共用同一版本号。
- SDK 文档中安装路径与示例说明适配 `SDK/` 子目录布局。

## [0.15.2] - 2026-12-20

EGLC 0.15.2：Review 修复——`filter_fields` 支持 JSON UTF-16 代理对转义键，并清理旧交付文档引用。

### Fixed

- `filter_fields` 现在按 JSON 规则合并 `\uD800`–`\uDBFF` 与后续 `\uDC00`–`\uDFFF` 代理对，emoji 等非 BMP 字符作为转义键时可正确匹配白名单；不再因单个代理对键把整个字段对象降级为 `{}`。孤立代理仍安全降级为 `{}`。
- `meta/AGENTS.md`、`meta/README.md`、`docs/ADOPT.md` 清理旧四件交付与不存在入口文件的引用，统一描述当前三件发布集（Source.tar.gz + CHANGELOG + SHA256SUMS）。

### Changed

- 版本号 0.15.1 → 0.15.2。
- 新增代理对转义键、ASCII 键共存与孤立代理输入的回归测试。

## [0.15.1] - 2026-12-20

EGLC 0.15.1：Review 修复——导出顺序、newest 分页稳定性、JSONL 单行保证与异步背压返回。

### Fixed

- `export` / `export_default` / `export_named` / `export_bundle` 现在遵守 `Query.order`：`NewestFirst` 按最新记录在前流式导出，`scope.txt` 的 `order` 与实际一致。
- `NewestFirst` 分页游标改为追加位置 `rev:<seg>#<frame offset>`，按分段名 + 帧偏移严格递减；并发写入或 `write_record` 回放旧时间戳不再导致分页漏记录；兼容旧 `rev:<ts_ns>:<seq>` 游标。
- `fields` 为合法 JSON 对象时在 `to_jsonl` / 导出中压缩为单行（对象字符串内的 `\n` 等转义保持原样），含缩进换行的 pretty JSON 不再破坏 JSONL 一条记录一行。
- 异步写队列满时本次写入返回 `ErrorKind::WouldBlock`（原返回 `Ok` 但记录已丢弃），同时维持 `health().dropped` 与 `last_failure = "queue_full"` 计数。
- 同步写入发生 I/O 错误时 `health().last_failure` 正确标为 `io_error`（原误标 `write_rejected`）。
- `enable_event = false` 时 `start_session` / `Session::finish` / drop 不再写出 `session.start` / `session.end` 事件记录，但同线程 diag 仍带 session id。
- `FsyncPolicy::Never` 在 `Writer` 析构时也遵守“不调用 fsync”，不再额外 `sync_data()`。

### Changed

- 版本号 0.15.0 → 0.15.1。
- 文档同步（`docs/API.md`、`docs/ARCHITECTURE.md`、`docs/REVIEW.md`、`docs/ADOPT.md`、`README.md`、`meta/AGENTS.md`）：newest 游标格式、异步队列满返回错误、fields 单行化与 session 事件开关。
- 新增回归测试：乱序时间戳下 newest 分页、newest 导出顺序、pretty fields JSONL 单行、禁用事件会话、同步 I/O 错误分类。

## [0.15.0] - 2026-12-20

EGLC 0.15.0：SDK 化整理——纯 Rust 日志库（Rust SDK）的完整形态。对外只保留 Rust 接口，补齐 SDK 文档、示例、集成测试与 CI。

### Added

- SDK 示例：`examples/audit_trail/`（异步写入、会话、`begin`/`finish`/`fail`、`filter_fields`、`diag_error`、游标分页、导出、support bundle、`stats`、`clear`）、`examples/log_bridge/`（`log` 门面）、`examples/readonly_reader/`（外部只读入口），以及 `examples/README.md`。
- 公共 API 集成测试：`tests/sdk_flow.rs`、`tests/log_bridge.rs`（只用 crate 公开导出的符号）。
- 一键门禁脚本 `scripts/ci.sh`（fmt、clippy `-D warnings`、默认与全特性测试、跑全部示例、`cargo doc`）。
- 文档：`docs/ARCHITECTURE.md`（模块结构、读写路径、可靠性保证）；`README.md` 与 `docs/API.md` 重写为完整 SDK 参考（Config 默认值表、Query/Page/Record/Stats/Health 字段、只读入口、feature 开关）。
- 根 `LICENSE`（MIT）；`Cargo.toml` 补齐 `repository` / `documentation` / `readme` / `keywords` / `categories` 与 docs.rs 元数据。
- `Record::to_json_line()`、`Page::to_jsonl()`：与 JSONL 导出完全相同的单行/整页文本编码，方便宿主自己做“复制日志”或自建 MCP 工具。
- 公开只读入口：`eglc::query`、`eglc::export`、`eglc::collect_stats`，外部只读进程不必 `Core::open`（不会触发 Writer 与 retention）。

### Changed

- 版本号 0.14.4 → 0.15.0（移除了 `mcp` feature 与 demo，按 SemVer 作为破坏性变更升 minor）。

### Fixed

- 同秒并发导出（`export_named` / `export_default` / `export_bundle`）改为原子占名：`create_new` / `create_dir` 失败于 `AlreadyExists` 时顺延后缀，不再出现两个调用方拿到同一路径、后写覆盖先写。
- `max_age_days` 设为“永久”类大值（> 约 20776 天）时，prune 的毫秒减法改为饱和：debug 构建不再 panic，release 构建不再把 cutoff 回绕成极大值而删光历史分段。
- 分页上限统一为 10000（原 MCP `triage` 的窗口限制不再存在）。
- 交付包名对齐 `EG-eglc-bundle-v0.15.0.zip`。
- 最小示例 `examples/minimal` 的 `version` 字段改为 `CARGO_PKG_VERSION`，不再写死 0.11.0。
- 消除 `cargo clippy --all-targets --all-features` 的全部 warning（`needless_borrow`、残留的 `mcp` cfg）。

### Removed

- 内置 MCP 服务端：`src/mcp.rs`、`src/bin/eglc-mcp.rs`、`mcp` feature 与 `eglc-mcp` 二进制。EGLC 只提供 Rust 接口，MCP 由宿主自行对接（映射建议见 `docs/MCP.md`）。
- Web Demo `demo.html` 及 demo 审计文件；`docs/PLATFORMS.md`、`platforms/android/` 平台适配层。EGLC 定位为纯 Rust 日志库。
- README / docs / `meta/AGENTS.md` 中对应的 demo、platforms、内置 MCP 条目与交付件描述（交付件由五件调整为四件：bundle、CHANGELOG、GUIDE、SHA256SUMS）。

## [0.14.4] - 2026-12-09

Android 平台适配：导出后直接弹系统分享菜单。

### Added

- `platforms/android/EgShare.kt`：把导出的 `.jsonl` 交给 `ACTION_SEND`，弹出系统分享菜单。
- `platforms/android/manifest-snippet.xml`、`res/xml/eglc_file_paths.xml`：`FileProvider` 现成声明。
- `docs/PLATFORMS.md` 补 Android 分享一段。

## [0.14.3] - 2026-12-09

导出改成系统分享：落盘一个文件，直接弹分享菜单。

### Changed

- Web Demo 的按钮改回“导出日志”：生成 `<host>-<时间>.jsonl` 文件并调用 `navigator.share` 弹系统分享菜单；浏览器不支持时回落下载。去掉应用内的复制弹窗。
- `docs/EXPORT.md` 新增“宿主 UI：导出即分享”，给出 Android `FileProvider` + `ACTION_SEND` 的标准接法。

## [0.14.2] - 2026-12-09

导出改成分享：点按钮直接弹出文本。

### Changed

- Web Demo 的“导出 JSONL”改为“分享日志”：点击弹出面板，显示 JSONL 文本和条数，一个“复制全部”按钮，不再走浏览器下载。
- 说明行改为“直接给出 JSONL 文本，复制就能贴”。

## [0.14.1] - 2026-12-05

Web Demo 的 MCP 改成一段话：一键复制，直接发给 AI。

### Changed

- MCP 分区只留提示词和“一键复制”按钮，提示词自带 token 和一句怎么用。
- 去掉工具清单、启动参数、运行状态一类内容。

## [0.14.0] - 2026-12-05

一个 token 接 MCP：只对接软件，没有设备通道。

### Added

- `eglc-mcp token --dir <logs>`：输出 `eglc1_` 开头的 token，内容是日志目录的 base64url。
- `eglc-mcp --token <token>`：用 token 启动，省掉 `--dir`。
- 新公开函数 `eglc::mcp::token` / `eglc::mcp::parse_token`；`Connect` 增加 `token` 字段。
- Web Demo 增加 MCP 分区：五个接口、可复制的 token、`--token` 启动方式。

### Changed

- `connect` 输出改为五份：Token 在最前，后面是 Claude Code / Cursor / VS Code / JSON。
- 文档去掉 ADB / 转发说明，明确进程只读宿主应用的日志目录。
- 修正 Web Demo 导出说明中重复的一句。

## [0.13.0] - 2026-12-03

一键连接：`eglc-mcp connect` 输出现成的客户端接入物，不用手写配置。

### Added

- `eglc-mcp connect --dir <logs>`：一次输出 Claude Code 命令、Cursor deeplink、VS Code 安装链接、`mcpServers` JSON，路径全部转绝对路径。
- `--client all|claude|cursor|vscode|json`：只取一种，`json` 适合脚本。
- 新公开函数 `eglc::mcp::connect` 与 `eglc::mcp::Connect`；内置 base64 与 URL 编码，零新增依赖。

### Changed

- CLI 用法扩为 `eglc-mcp --dir` 与 `eglc-mcp connect --dir` 两种。

## [0.12.0] - 2026-12-03

分享优先：日志默认直接返回，调用方不用再定位文件。

### Changed

- `export_logs` 改为 `share_logs`：默认把匹配记录作为 JSONL 文本返回，首行 `_meta` 带 `records` / `matched` / `has_more` / `next_cursor` / `truncated`；单次上限 40000 字符。
- `mode=file` 保留落盘导出：写入 `<dir>/exports/` 并返回路径，供需要文件的场景使用。
- 分享结果复用核心 `query::record_json`，与落盘 JSONL 同序列化；`has_more` 与游标直接取核心 `Page`。
- 文档、组件清单与工具 schema 同步新工具名。

## [0.11.1] - 2026-12-03

口径修正与去重：MCP 是承载通道，EGLC 交付的是五个日志接口；已有 MCP 直接接接口，不需要另装一套。

### Changed

- `docs/MCP.md`、`README.md`、`docs/ADOPT.md`、`meta/AGENTS.md` 统一为“接口是本体、MCP 是通道”：已有 MCP 客户端直接接 `triage` / `query_logs` / `sessions` / `stats` / `export_logs`。
- `docs/MCP.md` 新增接口 / 通道 / 实现分层表：新增传输只需把请求交给 `eglc::mcp::handle`，工具逻辑不复制。
- 去重：`mcp` 复用 `unique_export_path`、`Level::label()`、`reader::segment_bytes`；`last_minutes` 解析、字符截断、读失败映射各收敛为一处。
- 交付口径对齐 EGR-4.0：`demo` / `bundle` / `CHANGELOG` / `GUIDE` / `SHA256SUMS`。
- 无 API、无导出格式、无目录布局变更。

## [0.11.0] - 2026-12-03

新增可选 `mcp` feature：把日志目录暴露为只读 MCP 工具，AI 客户端在对话里就能直接读现场日志。默认不编译，核心 API、帧格式与导出格式不变。

### Added

- `mcp` feature 与 `eglc-mcp` 二进制：stdio JSON-RPC，一行一条消息；`--dir` 或 `EGLC_LOG_DIR` 指定日志目录。
- `eglc::mcp::serve_stdio` / `eglc::mcp::handle` / `eglc::mcp::Options`。
- 五个工具：`triage`（fatal/error/session 一次汇总）、`query_logs`（原生 Query + 游标）、`sessions`（会话列表带错误数）、`stats`、`export_logs`（只写 `<dir>/exports/`）。
- `docs/MCP.md`：启动、客户端配置、工具参数、Android 取日志方式与边界。

### Changed

- `docs/ADOPT.md` 分层表新增 MCP 行：需要时启用 feature，不需要时默认构建不含该二进制。
- 无核心 API、帧格式、JSONL 命名与目录布局变更；无新增依赖。

## [0.10.1] - 2026-11-30

接入文档从“能力清单”改成“分层接入”，组件能力不删，Demo 仍全量展示；宿主只接自己需要的层。

### Changed

- `docs/ADOPT.md` 新增“接入分层：按需接，不照搬 Demo”：最小接入为 `open` + 一种写入 + `export` + `close`，其余 query / session / health / environment / stats / support bundle / begin+end 按真实需求增加。
- `README.md` 明确 Demo 是能力展示，不是宿主接入清单。
- 版本号与示例统一到 0.10.1；无 API、无导出格式、无 JSONL 命名变更。

## [0.10.0] - 2026-11-30

参考 GestureEVO 的诊断日志实现，把与平台无关的异步队列、会话关联、隐私白名单、健康计数、独立崩溃写入和 support bundle 收敛进 Rust 核心；同时收口外部宿主 review 发现的嵌入问题。

### Added

- `Config.queue_capacity`：大于 0 时启用有界异步写入线程，`0` 保持调用线程同步写入（默认）。队列溢出、写失败和排队深度由 `Core::health()` 可见，不再静默丢失。
- `Core::start_session` / `Session` 与 `Query.session`：线程本地会话 id 自动写入每条 event/diag/begin/end，支持按会话导出；`session.start` / `session.end` 也是普通可查询记录。
- `Config.max_total_bytes` 与 `Config.app_version`：日志目录总字节预算、宿主版本报告。
- `Core::environment` / `Core::export_bundle`：support 目录包含 `logs.jsonl`、`environment.txt` 和隐私安全的 `scope.txt`。
- `eglc::privacy::filter_fields` / `eglc::filter_fields`：按宿主允许的 key 白名单裁剪 JSON 字段。
- `Core::diag_error` / `eglc::error_reason`：只记录稳定错误分类，不复制可能含路径、URL 或凭据的错误消息。

### Changed

- `.lgc` 帧格式升到 v2：第四个 payload `u16` 从保留位改为 `session_len`，session 字节追加在文件名字段之后；仍可读取 v1 旧分段。
- panic 记录改走独立 crash 文件与独立锁，不再等待主写入器；panic sink 改为 `Weak`，安装 hook 不再延长 Core 生命周期。
- 默认写入模式保持同步，避免审计事件在突发流量下被异步队列静默丢弃；需要后台写入的宿主显式设置 `queue_capacity`。

### Fixed

- 大于 65,535 字节的 action/message/file/session 与超过 4 MiB 的单条 payload 现在返回 `InvalidInput`，不再写出会被读取器截断的损坏帧。
- 非法但括号配平的 JSON 字段（如 `{"a":1,}`）现在包装为 `_raw`，不会污染 JSONL 导出。
- 同一秒内连续导出不再复用文件名覆盖前一份。
- `enable_event=false` 时 `finish` / drop 不再写出孤立 end 记录。
- panic unwind 期间 drop 的 `Op` 现在总是补写 end，不再留下只有 start 的孤儿操作。
- `log-bridge` 的级别映射修复：`log::error!` 在 `min_diag_level=info` 下不再被丢弃。
- `max_file_bytes` 可低至 4 KiB，按剩余空间触发 flush，不再被强制抬到 64 KiB。
- `max_files` / `max_age_days` 在重开已有日志目录时立即执行保留策略。
- 新增 `max_total_bytes` 预算裁剪，关闭分段与索引一起删除。
- 外部宿主 suite 的 log bridge 测试合并为单次全局 logger 安装，支持并行运行。

## [0.9.1] - 2026-11-29

按旧发布流程重新发版：发布检查在写 `SHARE` 前校验公开链接可达。

### Changed

- 版本升至 `0.9.1`；五件交付在旧发布流程下重跑。
- `SHARE` 的 `public.shareUrl` 以真实可访问的 123Pan 分享页作为前置条件。

## [0.9.0] - 2026-11-29

按旧发布流程交付五件：demo、bundle、CHANGELOG、SHA256SUMS 与 SHARE。

### Added

- `meta/identity.json`：作者、域名、命名空间与版权身份。
- `SHARE` 对接入口和五件发版目录。
- 组件清单增加 `slug`，根索引增加 `deliverySpec`。

### Changed

- 版本升至 `0.9.0`，交付层从两件改为五件。
- 发布文件统一使用 `EG-eglc-*` 命名。

## [0.8.0] - 2026-11-29

按旧发布规范升级为 Rust 组件 + 单文件 Web 演示的两件交付。

### Added

- `demo.html`：单文件 Web 演示，覆盖记录、查询、统计与 JSONL 导出。
- `docs/PLATFORMS.md`：七个平台的当前状态与接入差异。
- Android 优先、Web 演示优先的平台矩阵。

### Changed

- 交付规范升级；组件只保留 Rust crate 载体。
- 交付命名改为 `<STEM>-bundle.zip` + `<STEM>-demo.html`。
- 版本源保持 `Cargo.toml`，版本升到 `0.8.0`。

## [0.7.0] - 2026-11-28

按旧发布规范重构为单组件 Rust crate：根 `Cargo.toml` + `src/lib.rs`，发布包只交付组件源码。

### Added

- 8 条能力表：open / event / begin / diag / query / export / stats / clear。
- `schema/eglc-log.schema.json` 作为 JSONL 单行记录契约。
- `examples/minimal` 作为干净宿主的可运行接入示例。

### Changed

- crate 名改为 `eglc`，组件边界收敛为日志核心。
- 导出命名明确为宿主项目名：`<host>-<YYYYMMDD>-<HHMMSS>.jsonl`。
- 版本源统一到根 `Cargo.toml` 与 `meta/VERSION`。

## [0.6.1] - 2026-11-25

上一版组件语义修正：EGLC 只作为依赖寄生在宿主项目，日志文件名使用宿主项目名；图标用于开源仓库展示。

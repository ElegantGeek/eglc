# EGLC API

> 每个 `capabilities[].entry` 都必须出现在本文件；`egcs check` 用 C-06 核对。
> 本文件描述 `eglc` 0.15.1 的全部公开符号。所有可能失败的调用返回 `std::io::Result`。

## 快速导览

```rust
use eglc::{Config, Core, Phase, Query};

let core = Core::open(Config {
    dir: "logs".into(),
    app_id: "my_app".into(),
    ..Config::default()
})?;
core.event("app.start", Phase::Start, "cold start", r#"{"version":"0.15.1"}"#)?;
let (path, count) = core.export_default(&Query::default(), "MyApp")?;
println!("{count} records -> {}", path.display());
# Ok::<(), std::io::Error>(())
```

## 配置：`eglc::Config`

`Config` 全部字段公开，用 `..Config::default()` 只改需要项。

| 字段 | 类型 | 默认 | 说明 |
|---|---|---|---|
| `dir` | `PathBuf` | `logs` | `.lgc` 分段目录；`Core::open` 创建 |
| `app_id` | `String` | `app` | 项目标识，参与文件名清洗；保持稳定 |
| `app_version` | `String` | `unknown` | 只进入 support 环境报告 |
| `process_tag` | `String` | `main` | 同项目多进程区分 |
| `max_file_bytes` | `u64` | 8 MiB | 单分段轮转阈值 |
| `max_files` | `usize` | 8 | 保留分段数 |
| `max_age_days` | `u32` | 0（关） | 按天清理；超大值（“永久”）安全不剪 |
| `max_total_bytes` | `u64` | 64 MiB（0 关） | 目录总字节预算 |
| `fsync` | `FsyncPolicy` | `Batched` | `Never` / `Batched`（≤500ms）/ `Always` |
| `min_diag_level` | `Level` | `Info` | 低于它的 diag 直接丢弃 |
| `enable_event` | `bool` | `true` | event 流总开关，false 时 event/begin/session.start/end 不写 |
| `enable_diag` | `bool` | `true` | diag 流总开关 |
| `console` | `bool` | `false` | 同时镜像到 stderr |
| `tz_offset_min` | `i32` | 480 | 导出文件名本地时区偏移（分钟） |
| `queue_capacity` | `usize` | 0 | 0=同步写；>0=有界异步队列 |

## 核心句柄：`eglc::Core`

`Core` 可 `Clone`，所有克隆共享同一写入器、序号和计数；一个宿主进程一个 `Core`。

| 方法 | 签名 / 返回 | 说明 |
|---|---|---|
| `Core::open` | `(Config) -> io::Result<Core>` | 创建目录、打开/轮转分段、执行保留策略 |
| `dir` | `&Path` | 当前日志目录 |
| `config` | `&Config` | 打开时的配置 |
| `event` | `(&str action, Phase, &str message, &str fields) -> io::Result<()>` | 写审计事件；`fields` 须为 JSON 对象字符串（空串等价 `{}`） |
| `event_at` | `(..., &str file, u32 line)` | 同上，显式传调用位置 |
| `begin` | `(&str action, &str fields) -> Op` | 写 `start` 并返回成对操作守卫 |
| `diag` | `(Level, &str target, &str message, &str fields) -> io::Result<()>` | 写诊断日志，target 存为 `action` |
| `diag_at` | `(Level, target, message, fields, &str file, u32 line)` | 同上，显式位置 |
| `diag_error` | `(Level, target, message, &dyn Error) -> io::Result<()>` | 只写 `{"reason": error_reason(err)}`，不复制错误消息 |
| `write_record` | `(Record) -> io::Result<()>` | 写调用方自建记录；补 seq / ts / thread |
| `flush` | `() -> io::Result<()>` | 排空异步队列并落盘 |
| `query` | `(&Query) -> io::Result<Page>` | 先 flush 再查；分页、过滤、排序 |
| `export` | `(&Query, &Path) -> io::Result<u64>` | 流式导出 JSONL 到指定路径（创建/截断） |
| `export_default` | `(&Query, &str host) -> io::Result<(PathBuf, u64)>` | 写入 `<dir>/exports/<host>-<时间>.jsonl` |
| `export_named` | `(&Query, &Path dir, &str host) -> io::Result<(PathBuf, u64)>` | 写入指定目录，同秒不覆盖 |
| `export_bundle` | `(&Query, &Path dir, &str host) -> io::Result<SupportBundle>` | support 目录：`logs.jsonl` / `environment.txt` / `scope.txt` |
| `stats` | `() -> io::Result<Stats>` | 先 flush 再统计记录数、字节、分段、时间范围 |
| `health` | `() -> Health` | 队列深度、丢弃、写失败、最近失败类型 |
| `environment` | `() -> io::Result<String>` | 不含记录内容的宿主/配置/健康报告 |
| `clear` | `(u64 before_ns) -> io::Result<u64>` | 删除早于边界的整段；0 清空全部（含活跃段） |
| `start_session` | `(&str label) -> Session` | 开启线程本地会话；`enable_event=true` 时写 `session.start` |
| `current_session` | `() -> Option<String>` | 当前线程活动会话 id |
| `install_panic_hook` | `()` | 进程级 panic hook，panic 走独立 crash sink 记 Fatal |
| `set_min_diag_level` / `min_diag_level` | `(Level)` / `() -> Level` | 运行期诊断门槛 |
| `install_log_bridge` | `() -> Result<(), log::SetLoggerError>` | 仅 feature `log-bridge`：把 `log` 宏接到 diag 流 |

### 守卫类型

- **`Session`**（线程绑定，不可 `Send`）：`id() -> &str`；`finish(self) -> io::Result<()>` 写 `session.end`；drop 时自动写 `session.end`。存活期间同线程所有 `event` / `diag` 自动带 `session`。`enable_event=false` 时不写 `session.start` / `session.end`，但 diag 仍带 session id。
- **`Op`**（`begin` 返回）：`action() -> &str`；`finish(self)` 写 `end`（message `"ok"`）；`finish_with(self, message, fields)`；`fail(self, message)` 写 `fail`；drop 未收尾时自动写 `end`（message `"auto"`）。`start` / `end` 共享开始时的 session 与调用位置，`duration_ns` 自动计算。

## 查询：`eglc::Query` 与 `eglc::Page`

`Query` 字段（`#[derive(Clone, Debug)]`，已实现 `Default`）：

| 字段 | 类型 | 默认 | 说明 |
|---|---|---|---|
| `kind` | `Option<Kind>` | `None` | `None`=两流；`Some(Kind::Event)` / `Some(Kind::Diag)` |
| `min_level` | `Option<Level>` | `None` | 级别下界（含） |
| `max_level` | `Option<Level>` | `None` | 级别上界（含） |
| `from_ns` | `u64` | 0 | 起始时间戳（ns，含）；0=不限 |
| `to_ns` | `u64` | 0 | 截止时间戳（ns，含）；0=不限 |
| `action_prefix` | `String` | 空 | 动作/目标前缀，区分大小写 |
| `keyword` | `String` | 空 | 关键字，ASCII 不区分大小写，匹配 action/message/fields/file |
| `session` | `Option<String>` | `None` | 精确 session id |
| `cursor` | `Option<String>` | `None` | 上一页的 `next_cursor` |
| `limit` | `usize` | 200 | 每页条数，内部硬上限 10000 |
| `order` | `Order` | `OldestFirst` | `OldestFirst`（游标 `<seg>#<next offset>`）/ `NewestFirst`（游标 `rev:<seg>#<frame offset>`） |

`Query` 的 `order` 同时作用于 `query` 与 `export`：`export` 按请求顺序写出匹配记录；`cursor` 仅用于 `query` 翻页，`export` 总是导出全部匹配项。

`Page`：`items: Vec<Record>`、`next_cursor: Option<String>`、`has_more: bool`；方法 `to_json() -> String`（`{"items":[...],"has_more":bool,"next_cursor":...,"count":N}`）、`to_jsonl() -> String`（每条一行，与导出一致）。`has_more` 仅在确实还有匹配记录时为真；游标只在 `has_more` 时有意义。

## 记录：`eglc::Record`

字段公开：`seq: u64`、`ts_ns: u64`、`kind: Kind`、`level: Level`、`phase: Phase`、`thread_id: u64`、`line: u32`、`duration_ns: u64`、`action: String`、`message: String`、`fields: String`（原始 JSON 对象文本）、`file: String`、`session: String`。

- `Record::new_event(action, phase, message, fields) -> Record`：构造 event（`phase == Fail` 时 level 为 Error，否则 Info）。
- `Record::to_json_line() -> String`：单条 JSON 行（无换行），与导出编码逐字节一致。字段定义见 `schema/eglc-log.schema.json`。

## 枚举

| 类型 | 值 / 方法 |
|---|---|
| `Level` | `Trace` / `Debug` / `Info` / `Warn` / `Error` / `Fatal`；`from_u8(u8)`、`parse(&str) -> Option<Level>`、`as_str()`、`label()` |
| `Phase` | `Start` / `End` / `Fail` / `Info` / `None`；`parse(&str) -> Option<Phase>`、`as_str()` |
| `Kind` | `Event`（审计）/ `Diag`（诊断）；`as_str()` |
| `Order` | `OldestFirst`（默认）/ `NewestFirst` |
| `FsyncPolicy` | `Never` / `Batched` / `Always`；`from_u8` |

## 结果类型

- **`Stats`**：`records: u64`、`bytes: u64`、`segments: u64`、`dropped: u64`、`oldest_ns: u64`、`newest_ns: u64`。
- **`Health`**：`queued: usize`、`dropped: u64`、`failed_writes: u64`、`last_failure: &'static str`（`none` / `queue_full` / `io_error` / `worker_gone` / `write_rejected`）、`last_failure_ns: u64`。
- **`SupportBundle`**：`dir`、`log_path`、`environment_path`、`scope_path: PathBuf`、`records: u64`。`environment.txt` 不含记录内容；`scope.txt` 只说过滤范围，不含关键字原文。

## 只读入口（外部进程 / 自建 MCP 进程）

这些自由函数只读目录，不打开 Writer、不执行 retention，可以和宿主进程同时访问同一目录：

| 函数 | 签名 | 说明 |
|---|---|---|
| `eglc::query` | `(&Path dir, &Query) -> io::Result<Page>` | 同 `Core::query`，不 flush（调用方可先读已落盘数据） |
| `eglc::export` | `(&Path dir, &Query, &Path out) -> io::Result<u64>` | 同 `Core::export`（目标文件创建/截断） |
| `eglc::collect_stats` | `(&Path dir, u64 dropped) -> io::Result<Stats>` | 统计；外部进程传 `0` |

## 其他自由函数

| 符号 | 说明 |
|---|---|
| `eglc::export_file_name` | `(host: &str, ts_ns: u64, tz_offset_min: i32) -> String`，生成 `<项目名>-<YYYYMMDD>-<HHMMSS>.jsonl` |
| `eglc::sanitize_project` | 清洗项目名：保留字母数字 `-` `_`，其他折叠为 `-`，最长 48 字符，空名降级 `app` |
| `eglc::filter_fields` | 按 key 白名单裁剪 JSON 字段对象；同 `eglc::privacy::filter_fields` |
| `eglc::error_reason` | `&dyn Error -> &'static str` 稳定错误分类（穿透 `source()` 找 `io::ErrorKind`：`not_found`、`permission_denied`、`timed_out`、`connection_refused` 等；未知为 `io_error` / `error`） |
| `eglc::now_ns` | Unix 纳秒时间戳 |

## Feature 开关

| feature | 默认 | 作用 |
|---|---|---|
| `log-bridge` | 关 | 编译 `Core::install_log_bridge()`，把 `log` 门面（`log ^0.4`）接入诊断流 |

没有其他 feature；EGLC 不内置 MCP 服务端、不带二进制 target。

## 写入模式与健康

`queue_capacity = 0`（默认）：`event` / `diag` 在调用线程同步写，返回值即写入结果。`queue_capacity > 0`：有界队列 + 后台线程，`event` 返回 `Ok` 表示已入队；队列满时不阻塞调用方，返回 `ErrorKind::WouldBlock`，同时计入 `health().dropped`、`last_failure = "queue_full"`。`flush` / `query` / `stats` / `export` 会先排空队列。

## 会话与 support bundle

```rust
let session = core.start_session("import");
core.event("import.start", Phase::Start, "begin", "{}")?;
// ... 同一线程的 event/diag 自动带 session id ...
session.finish()?;

let bundle = core.export_bundle(
    &Query { session: Some("s-...".into()), ..Query::default() },
    std::path::Path::new("support"),
    "MyApp",
)?;
```

`export_bundle` 产出目录，不引入 zip 依赖；宿主需要压缩时自行打包。

## 隐私

`eglc::privacy::filter_fields` 是 key 白名单，不是通用脱敏器：

```rust
let safe = eglc::filter_fields(r#"{"token":"abc","count":3}"#, &["count"]);
assert_eq!(safe, r#"{"count":3}"#);
```

`Core::diag_error` 只保存稳定分类，不保存错误消息。

## 导出文件规则（硬约束）

- 日志正文是 **JSON Lines**，扩展名固定 `.jsonl`，不是 `.txt`。
- 文件名固定为 `<项目名>-<YYYYMMDD>-<HHMMSS>.jsonl`，项目名由宿主传入，不能写 `EGLC`。
- 日期时间按 `tz_offset_min` 的本地时间生成；同一秒重复（含并发）导出自动追加 `-2`、`-3`…，不覆盖。
- 记录按 `order`（默认 `OldestFirst`）写出，一条一行，UTF-8 无 BOM，LF 结尾；`fields` 是合法 JSON 对象时会压缩为单行，对象内字符串里的转义换行 `\n` 保持原样，保证每条记录占一行。
- 详细规则见 `docs/EXPORT.md`。

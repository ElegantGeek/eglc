# EGLC API

> 本文件是 `eglc` 0.17.1 的公开 API 参考。所有可能失败的调用返回 `std::io::Result`。

## 快速导览

```rust
use eglc::{Config, Core, Level, Query};

let core = Core::open(Config {
    dir: "logs".into(),
    app_id: "my_app".into(),
    ..Config::default()
})?;
core.info("app", "cold start", r#"{"version":"0.17.1"}"#)?;
let page = core.query(&Query {
    min_level: Some(Level::Warn),
    ..Query::default()
})?;
let out = core.dir().join("export.jsonl");
let count = core.export(&Query::default(), &out)?;
println!("{} records -> {}", count, out.display());
# Ok::<(), std::io::Error>(())
```

## 配置：`eglc::Config`

`Config` 全部字段公开，用 `..Config::default()` 只改需要项。

| 字段 | 类型 | 默认 | 说明 |
|---|---|---|---|
| `dir` | `PathBuf` | `logs` | `.lgc` 分段目录；`Core::open` 创建 |
| `app_id` | `String` | `app` | 项目标识，参与分段文件名清洗；保持稳定 |
| `process_tag` | `String` | `main` | 同项目多进程区分 |
| `max_file_bytes` | `u64` | 8 MiB | 单分段轮转阈值（低至 4 KiB 生效） |
| `max_files` | `usize` | 8 | 保留分段数 |
| `max_age_days` | `u32` | 0（关） | 按天清理；超大值安全不剪 |
| `max_total_bytes` | `u64` | 64 MiB（0 关） | 目录总字节预算 |
| `fsync` | `FsyncPolicy` | `Batched` | `Never` / `Batched`（≤500ms）/ `Always` |
| `min_level` | `Level` | `Info` | 低于它的记录直接丢弃（打开时初值） |
| `console` | `bool` | `false` | 同时镜像到 stderr |
| `queue_capacity` | `usize` | 0 | 0=同步写；>0=有界异步队列 |

## 核心句柄：`eglc::Core`

`Core` 可 `Clone`，所有克隆共享同一写入器、序号和计数；一个宿主进程一个 `Core`。

| 方法 | 签名 / 返回 | 说明 |
|---|---|---|
| `Core::open` | `(Config) -> io::Result<Core>` | 创建目录、打开/轮转分段、执行保留策略 |
| `dir` | `&Path` | 当前日志目录 |
| `config` | `&Config` | 打开时的配置 |
| `log` | `(Level, &str target, &str message, &str fields) -> io::Result<()>` | 写结构化记录；`fields` 须为 JSON 对象字符串（空串等价 `{}`），自动记录调用位置 |
| `log_at` | `(Level, target, message, fields, &str file, u32 line)` | 同上，显式传调用位置 |
| `trace` / `debug` / `info` / `warn` / `error` / `fatal` | `(&str target, &str message, &str fields) -> io::Result<()>` | 对应级别的便捷方法 |
| `write_record` | `(Record) -> io::Result<()>` | 写调用方自建记录；补 seq / ts / thread |
| `flush` | `() -> io::Result<()>` | 排空异步队列并落盘 |
| `query` | `(&Query) -> io::Result<Page>` | 先 flush 再查；分页、过滤、排序 |
| `export` | `(&Query, &Path) -> io::Result<u64>` | 流式导出 JSONL 到指定路径（创建/截断；父目录须已存在） |
| `stats` | `() -> io::Result<Stats>` | 先 flush 再统计记录数、字节、分段、时间范围 |
| `health` | `() -> Health` | 队列深度、丢弃、写失败、最近失败类型 |
| `clear` | `(u64 before_ns) -> io::Result<u64>` | 删除早于边界的整段；0 清空全部（含活跃段）；返回删除的分段文件数（非记录数） |
| `set_min_level` / `min_level` | `(Level)` / `() -> Level` | 运行期最低记录级别 |
| `install_panic_hook` | `()` | 仅 feature `panic-hook`：进程级 panic hook，panic 走独立 crash sink 记 Fatal |
| `install_log_bridge` | `() -> Result<(), log::SetLoggerError>` | 仅 feature `log-bridge`：把 `log` 宏接到日志流 |

## 查询：`eglc::Query` 与 `eglc::Page`

`Query` 字段（`#[derive(Clone, Debug)]`，已实现 `Default`）：

| 字段 | 类型 | 默认 | 说明 |
|---|---|---|---|
| `min_level` | `Option<Level>` | `None` | 级别下界（含） |
| `max_level` | `Option<Level>` | `None` | 级别上界（含） |
| `from_ns` | `u64` | 0 | 起始时间戳（ns，含）；0=不限 |
| `to_ns` | `u64` | 0 | 截止时间戳（ns，含）；0=不限 |
| `target_prefix` | `String` | 空 | target 前缀，区分大小写 |
| `keyword` | `String` | 空 | 关键字，ASCII 不区分大小写，匹配 target/message/fields/file |
| `cursor` | `Option<String>` | `None` | 上一页的 `next_cursor` |
| `limit` | `usize` | 200 | 每页条数，内部硬上限 10000 |
| `order` | `Order` | `OldestFirst` | `OldestFirst`（游标 `<seg>#<next offset>`）/ `NewestFirst`（游标 `rev:<seg>#<frame offset>`） |

`Query` 的 `order` 同时作用于 `query` 与 `export`：`export` 按请求顺序写出匹配记录；`cursor` 仅用于 `query` 翻页，`export` 忽略 `limit` 与 `cursor`，总是导出全部匹配项。

`Page`：`items: Vec<Record>`、`next_cursor: Option<String>`、`has_more: bool`；方法 `to_json() -> String`（`{"items":[...],"has_more":bool,"next_cursor":...,"count":N}`）、`to_jsonl() -> String`（每条一行，与导出一致）。`has_more` 仅在确实还有匹配记录时为真；`next_cursor` 仅在 `has_more` 为真时返回 `Some`。

## 记录：`eglc::Record`

字段公开：`seq: u64`、`ts_ns: u64`、`level: Level`、`target: String`、`message: String`、`fields: String`（原始 JSON 对象文本）、`file: String`、`line: u32`、`thread_id: u64`。

- `Record::new(level, target, message, fields) -> Record`：构造记录（`seq`/`ts_ns`/`file`/`line`/`thread_id` 为 0，由 `Core::write_record` 填充）。
- `Record::to_json_line() -> String`：单条 JSON 行（无换行），与导出编码逐字节一致。
- `eglc::record_json(&mut String, &Record)`：向缓冲区追加同编码 JSON（无分配拼接，供宿主自定义封装）。

JSON 记录字段：`seq`、`ts_ns`、`ts`（UTC ISO）、`level`、`target`、`message`、`fields`、`file`、`line`、`thread`。字段定义见 `schema/eglc-log.schema.json`。

## 枚举

| 类型 | 值 / 方法 |
|---|---|
| `Level` | `Trace` / `Debug` / `Info` / `Warn` / `Error` / `Fatal`；`from_u8(u8)`、`parse(&str) -> Option<Level>`、`as_str()`、`label()` |
| `Order` | `OldestFirst`（默认）/ `NewestFirst` |
| `FsyncPolicy` | `Never` / `Batched` / `Always`；`from_u8` |

## 结果类型

- **`Stats`**：`records: u64`、`bytes: u64`、`segments: u64`、`dropped: u64`、`oldest_ns: u64`、`newest_ns: u64`。
- **`Health`**：`queued: usize`、`dropped: u64`、`failed_writes: u64`、`last_failure: &'static str`（`none` / `queue_full` / `io_error` / `worker_gone` / `write_rejected`）、`last_failure_ns: u64`。

## 只读入口（外部进程 / 自建 MCP 进程）

这些自由函数只读目录，不打开 Writer、不执行 retention，可以和宿主进程同时访问同一目录：

| 函数 | 签名 | 说明 |
|---|---|---|
| `eglc::query` | `(&Path dir, &Query) -> io::Result<Page>` | 同 `Core::query`，不 flush（调用方可先读已落盘数据） |
| `eglc::export` | `(&Path dir, &Query, &Path out) -> io::Result<u64>` | 同 `Core::export`（目标文件创建/截断；父目录须已存在） |
| `eglc::export_new` | `(&Path dir, &Query, &Path out) -> io::Result<u64>` | 目标文件必须不存在（`create_new` 原子占名） |
| `eglc::collect_stats` | `(&Path dir, u64 dropped) -> io::Result<Stats>` | 统计；外部进程传 `0` |

## 其他自由函数

| 符号 | 说明 |
|---|---|
| `eglc::now_ns` | Unix 纳秒时间戳 |
| `eglc::record_json` | 向 `String` 追加与 JSONL 导出逐字节一致的记录 JSON |

## Feature 开关

| feature | 默认 | 作用 |
|---|---|---|
| `log-bridge` | 关 | 编译 `Core::install_log_bridge()`，把 `log` 门面（`log ^0.4`）接入日志流 |
| `panic-hook` | 关 | 编译 `Core::install_panic_hook()`，panic 走独立 crash sink 写 Fatal 记录 |

没有其他 feature；EGLC 不内置 MCP 服务端、不带二进制 target。

## 写入模式与健康

`queue_capacity = 0`（默认）：`log` 在调用线程同步写，返回值即写入结果。`queue_capacity > 0`：有界队列 + 后台线程，`log` 返回 `Ok` 表示已入队；队列满时不阻塞调用方，返回 `ErrorKind::WouldBlock`，同时计入 `health().dropped`、`last_failure = "queue_full"`。`flush` / `query` / `stats` / `export` 会先排空队列。

## 日志写法建议

- `target` 用点分短名（`app`、`net`、`storage`、`net.retry`），`Query { target_prefix: "net.".into(), .. }` 可按子系统筛选。
- `message` 是给人与日志查看器看的一行说明；结构化数据放 `fields`（合法 JSON 对象）。
- 业务方自行避免把 token、密码、手机号等敏感内容放进 `message` / `fields`；SDK 不做字段裁剪或脱敏（见 `docs/LOGGING.md`）。

# 架构与可靠性

## 定位

EGLC 是一个进程内嵌的 Rust 日志 SDK（library crate）。它不启动服务、不监听端口、不引入异步运行时，也不依赖 serde；默认只依赖 `std`。宿主把 `Core` 当作一个线程安全的句柄使用，所有存储、索引、查询与编码细节都封装在 crate 内。

## 组件地图

SDK 由一组只通过 Cargo 依赖单向连接的组件 crate 组成；`SDK/src/lib.rs` 的 `eglc` crate 只做公开 API 门面与 re-export，不承载实现。

| 组件 | 位置 | 职责 |
|---|---|---|
| `eglc`（门面） | `SDK/src/lib.rs` | 对外统一入口，re-export 原公开 API |
| `eglc-core` | `components/eglc-core` | 运行时：`Config` / `Core` / `Session` / `Op` / `Health` / support bundle / panic 与 log 桥 |
| `eglc-model` | `components/eglc-model` | `Record` 模型、`Level` / `Phase` / `Kind` 枚举、`to_json_line()` 与记录 JSON 序列化 |
| `eglc-time` | `components/eglc-time` | `now_ns`、UTC ISO 时间与本地导出时间格式化 |
| `eglc-json` | `components/eglc-json` | 零依赖 JSON 字符串转义、对象校验与字段解析辅助 |
| `eglc-format` | `components/eglc-format` | 帧编码/解码（LGC1 v2，CRC32，payload 长度上限 4 MiB）与记录校验 |
| `eglc-privacy` | `components/eglc-privacy` | `filter_fields` key 白名单 |
| `eglc-index` | `components/eglc-index` | `.idx` 稀疏索引读写与校验（CRC 保护；损坏时退化为整段扫描） |
| `eglc-reader` | `components/eglc-reader` | 分段枚举、帧遍历、游标格式、统计 |
| `eglc-writer` | `components/eglc-writer` | 分段写入器：追加、轮转、稀疏索引、保留策略（prune）、fsync 策略 |
| `eglc-sink` | `components/eglc-sink` | 同步写入 / 有界异步队列（后台线程）与健康计数 |
| `eglc-crash` | `components/eglc-crash` | 独立 crash sink：panic 记录写入 `*-crash-*.lgc`，不经过普通写入器锁 |
| `eglc-query` | `components/eglc-query` | `Query` / `Matcher` / `Page`；oldest（下一帧偏移游标）与 newest（`rev:<seg>#<frame offset>` 游标 + 索引倒序块扫描）两种分页 |
| `eglc-export` | `components/eglc-export` | JSONL 流式导出、`export_new` 原子占名、`<项目名>-<YYYYMMDD>-<HHMMSS>.jsonl` 命名与项目名清洗 |

## 写入路径

1. `Core::event` / `diag` 构造 `Record`，补 `seq`（进程内单调）、`ts_ns`、`thread_id`、调用位置，并注入线程本地 `session`。
2. `Inner::write` 校验 action/message/file/session 长度与总 payload 上限；`fields` 原样存储，输出 JSONL 时若为合法对象则压缩为单行（非法对象包装为 `_raw`）；`diag` 先过 `min_diag_level` 门槛。
3. 同步模式直接进 `Writer`；异步模式进有界 `mpsc` 队列，由后台 worker 串行写（保持单写者）。
4. `Writer` 把帧追加到缓冲区，达到 32 KiB 阈值或轮转条件时落盘到 `.lgc`，同时把每块首帧偏移写入 `.idx`。
5. 轮转 / 重开 / 统计时执行保留策略：`max_files`、`max_age_days`、`max_total_bytes`。

## 读取路径

- **oldest 分页**：按文件名（时间序）顺序遍历分段，游标是 `分段名#下一帧偏移`，从游标位置继续顺序扫描匹配记录。
- **newest 分页**：倒序遍历分段，借助 `.idx` 的块边界只解码需要的块；游标是 `rev:<seg>#<frame offset>`，按追加位置（分段名 + 帧偏移）严格递减，不依赖 `(ts_ns, seq)`，因此并发写入或回放旧时间戳也不会漏记录（仍兼容旧 `rev:<ts_ns>:<seq>` 游标）。
- 索引缺失或损坏（CRC 不匹配）时退化为整段线性扫描，结果仍然正确。
- 所有读取对损坏帧采取"停在第一处损坏"策略，此前已写入的记录依然可读。

## 可靠性保证

- **帧完整性**：每帧头部 + payload 带 CRC32；`read_exact` 遇到 EOF 视为尾部未完成帧并停止。崩溃只丢最后未写完的帧。
- **panic 捕获**：`install_panic_hook` 注册进程级 hook，panic 记录写独立 crash 分段，不等待普通写入器锁，避免死锁；支持同一进程重复调用（只保留最近 Core，不重复挂钩子）。
- **导出不覆盖**：同秒命名通过 `create_new` / `create_dir` 原子抢占，并发导出各得不同文件；失败时顺延 `-2`、`-3`…
- **保留策略下溢保护**：`max_age_days` 极大值按饱和计算（等同本次不按年龄删除），不会 panic 或误删全部历史段。
- **队列背压可见**：异步队列满时不阻塞调用方，本次写入返回 `ErrorKind::WouldBlock`，丢弃计数与原因通过 `health()` 暴露。
- **隐私边界**：`diag_error` 不写错误消息；`filter_fields` 只保留白名单 key；`export_bundle` 的 `scope.txt` 不写关键字原文。

## 并发模型

- 单写者：同步模式由调用方线程经 `Mutex` 串行；异步模式由唯一 worker 串行。
- `Core` 可 `Clone` 并跨线程共享（`Arc<Inner>`）；`Session` 是线程本地守卫，不可跨线程移动；`Op` 可在线程间移动但 session 在开始时捕获。
- `query` / `stats` / `export` 在调用前先 flush，保证读到当前进程已写入的记录。

## 设计边界

- 不提供全局 logger、不接管 `log` 门面（除非宿主显式启用 `log-bridge` 并调用 `install_log_bridge`）。
- 不定义业务事件名；命名规范见 `docs/EVENT_SCHEMA.md`。
- 不提供 UI、不提供 MCP 服务端、不提供平台适配层；这些由宿主基于公开接口自行实现（见 `docs/MCP.md`）。
- 不承诺跨进程同时写入同一目录：同一日志目录只应有一个 Writer。

# 架构与可靠性

## 定位

EGLC 是一个进程内嵌的 Rust 日志 SDK（library crate）。它不启动服务、不监听端口、不引入异步运行时，也不依赖 serde；默认只依赖 `std`。宿主把 `Core` 当作一个线程安全的句柄使用，所有存储、索引、查询与编码细节都封装在 crate 内。

## 组件地图

SDK 由 4 个通过 Cargo 依赖单向连接的组件 crate + 1 个门面 crate 组成；`SDK/src/lib.rs` 的 `eglc` crate 只做公开 API 门面与 re-export，不承载实现。

| 组件 | 位置 | 职责 |
|---|---|---|
| `eglc`（门面） | `SDK/src/lib.rs` | 对外统一入口，re-export 公开 API |
| `eglc-core` | `components/eglc-core` | 运行时：`Config` / `Core` / `Health`、级别写入与筛选、panic hook（可选）与 log 桥 |
| `eglc-storage` | `components/eglc-storage` | 日志存储引擎：`Record` / `Level`、LGC1 帧编解码与 CRC、零依赖 JSON 校验与转义、时间格式、`.idx` 稀疏索引、分段读写、保留策略、同步/异步 sink、统计 |
| `eglc-query` | `components/eglc-query` | `Query` / `Matcher` / `Page`；oldest（下一帧偏移游标）与 newest（`rev:<seg>#<frame offset>` 游标 + 索引倒序块扫描）两种分页 |
| `eglc-export` | `components/eglc-export` | JSONL 流式导出与 `export_new` 原子占名 |

依赖方向：`eglc-core -> eglc-export -> eglc-query -> eglc-storage`；`eglc` 门面依赖四个组件。

## 写入路径

1. `Core::log` / 级别便捷方法构造 `Record`，补 `seq`（进程内单调）、`ts_ns`、`thread_id`、调用位置；低于 `min_level` 的记录直接丢弃。
2. `Inner::write` 校验 target/message/file 长度与总 payload 上限；`fields` 原样存储，输出 JSONL 时若为合法对象则压缩为单行（非法对象包装为 `_raw`）。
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
- **panic 捕获（可选 feature `panic-hook`）**：`install_panic_hook` 注册进程级 hook，panic 记录写独立 crash 分段（`*-crash-*.lgc`），不等待普通写入器锁，避免死锁；支持同一进程重复调用（只保留最近 Core，不重复挂钩子）。
- **原子导出**：`export_new` 用 `create_new` 抢占目标文件，已存在返回 `AlreadyExists`；是否重命名新路径由宿主决定。
- **保留策略下溢保护**：`max_age_days` 极大值按饱和计算（等同本次不按年龄删除），不会 panic 或误删全部历史段。
- **队列背压可见**：异步队列满时不阻塞调用方，本次写入返回 `ErrorKind::WouldBlock`，丢弃计数与原因通过 `health()` 暴露。

## 并发模型

- 单写者：同步模式由调用方线程经 `Mutex` 串行；异步模式由唯一 worker 串行。
- `Core` 可 `Clone` 并跨线程共享（`Arc<Inner>`）。
- `query` / `stats` / `export` 在调用前先 flush，保证读到当前进程已写入的记录。

## 设计边界

- 不提供全局 logger、不接管 `log` 门面（除非宿主显式启用 `log-bridge` 并调用 `install_log_bridge`）。
- 不定义业务 target 名或字段规范；写法建议见 `docs/LOGGING.md`。
- 不提供字段白名单、脱敏、错误分类、会话/成对操作、support bundle、导出命名策略；这些属于宿主业务层。
- 不提供 UI、不提供 MCP 服务端、不提供平台适配层；这些由宿主基于公开接口自行实现（见 `docs/MCP.md`）。
- 不承诺跨进程同时写入同一目录：同一日志目录只应有一个 Writer；外部进程用只读入口访问。

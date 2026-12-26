# 0.17.0 精简记录

0.17.0 将 EGLC 收敛为通用 Rust 日志 SDK：只保留「结构化日志记录 + 分段存储 + 查询 + 导出 + 可选 log/panic 钩子」，去除从特定宿主业务带入的能力和过细拆分。

## 组件变化

- 13 个组件 crate 精简为 4 个，加 `eglc` 门面：
  - `eglc-core`：`Config` / `Core` / `Health` 与写入、查询、导出、清理入口。
  - `eglc-storage`：合并原 `eglc-model`、`eglc-format`、`eglc-time`、`eglc-json`、`eglc-index`、`eglc-reader`、`eglc-writer`、`eglc-sink`。
  - `eglc-query`、`eglc-export`：查询与 JSONL 导出。
- 删除独立 `eglc-privacy`、`eglc-crash` 组件。

## API 变化

| 移除 | 替代 / 说明 |
|---|---|
| `Kind` / `Phase`、`Core::event` / `diag` / `diag_error` | 统一为 `Core::log(level, target, message, fields)` 与 `trace`/`debug`/`info`/`warn`/`error`/`fatal` |
| `Session` / `Op`、`start_session` / `begin` | 无；需要关联信息由宿主写入 `fields` |
| `SupportBundle`、`export_bundle`、`environment` | 无；需要时由宿主用 `query`/`export`/`stats` 自行组装 |
| `export_default`、`export_named`、`export_file_name`、`sanitize_project` | 宿主指定 `out_path`；`export` 创建/截断，`export_new` 原子占名 |
| `filter_fields`、`eglc::privacy`、`error_reason` | 无；脱敏与错误分类由宿主业务层处理 |
| `Config::{app_version, min_diag_level, enable_event, enable_diag, tz_offset_min}` | `Config.min_level`；其余删除 |
| `Query::{kind, action_prefix, session}` | `Query.target_prefix`；`min_level`/`max_level` 直接筛选 |
| `Record::{kind, phase, action, session, duration_ns}` | `Record.target`；统一日志字段 |
| 独立 crash crate | feature `panic-hook`，实现内聚在 `eglc-core` |

## 兼容性

- 旧 `.lgc` 分段（v1 与 0.16 的 v2）仍可读取：解码器跳过旧 v2 的 session 字节。
- 新导出 JSONL 字段为 `seq` / `ts_ns` / `ts` / `level` / `target` / `message` / `fields` / `file` / `line` / `thread`。

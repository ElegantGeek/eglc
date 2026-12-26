# EGLC 示例

每个示例都是独立的小 crate，通过 `path = "../.."` 依赖 SDK crate，不在仓库根 workspace 成员中。

| 示例 | 内容 | 运行 |
|---|---|---|
| `minimal/` | 最小宿主：打开、写一条记录、导出 JSONL | `cargo run --manifest-path examples/minimal/Cargo.toml` |
| `full_flow/` | 全流程：异步写入、级别筛选、游标分页、JSONL 导出、`stats`、`clear`、可选 panic hook | `cargo run --manifest-path examples/full_flow/Cargo.toml` |
| `log_bridge/` | feature `log-bridge`：把 `log::info!` / `log::warn!` 接入 EGLC 日志流 | `cargo run --manifest-path examples/log_bridge/Cargo.toml` |
| `readonly_reader/` | 只读进程：`eglc::query` / `eglc::export` / `eglc::collect_stats`，不打开 Writer | `cargo run --manifest-path examples/readonly_reader/Cargo.toml` |

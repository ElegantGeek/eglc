# EGLC 示例

每个示例都是独立的小 crate，通过 `path = "../.."` 依赖 SDK crate，不在仓库根 workspace 成员中。

| 示例 | 内容 | 运行 |
|---|---|---|
| `minimal/` | 最小宿主：打开、写一条 `app.start`、按宿主名导出 | `cargo run --manifest-path examples/minimal/Cargo.toml` |
| `audit_trail/` | 全流程：异步写入、会话、`begin`/`finish`/`fail`、隐私白名单、`diag_error`、游标分页、`export_default`、`export_bundle`、`stats`、`clear` | `cargo run --manifest-path examples/audit_trail/Cargo.toml` |
| `log_bridge/` | feature `log-bridge`：把 `log::info!` / `log::warn!` 接入 EGLC 诊断流 | `cargo run --manifest-path examples/log_bridge/Cargo.toml` |
| `readonly_reader/` | 只读进程：`eglc::query` / `eglc::export` / `eglc::collect_stats`，不打开 Writer | `cargo run --manifest-path examples/readonly_reader/Cargo.toml` |

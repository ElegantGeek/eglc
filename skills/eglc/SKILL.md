---
name: eglc
description: "V1.0.0 · 把纯 Rust 日志 SDK EGLC（Elegant Geek Log Core）接进宿主项目并用起来，以及维护 EGLC 自身：依赖接入、Core 配置、event/diag 写入、session/Op、游标查询、JSONL 导出、support bundle、只读进程接口、log 门面、自建 MCP 对接、SDK 迭代与 skill 同步。触发词：EGLC、接入 EGLC、用 EGLC 写日志、EGLC SDK、eglc 依赖、EGLC 查询导出、EGLC 日志、给项目接日志、升级 EGLC、同步 EGLC skill。仅当涉及 EGLC 的接入、使用或维护时使用；不用于非 EGLC 日志库选型、通用日志概念问答。"
metadata:
  version: "1.0.0"
  category: "workflow"
  tags: "rust, logging, sdk, eglc, audit, mcp"
  owner: "ElegantGeek"
---

# EGLC — 接入、使用与维护

纯 Rust 嵌入式日志 SDK：`event`（审计）+ `diag`（诊断）双流、分段存储、游标分页、JSONL 导出；默认零依赖、`#![forbid(unsafe_code)]`。不内置 MCP、无 demo、无平台层。完整签名以仓库 `docs/API.md` 为准；适配 EGLC 0.15.0。

## 流程（宿主接入）

1. **判边界**：往 Rust 宿主接/用 EGLC → 第 2 步；改 EGLC 自身源码、发版或同步本 skill → 转「维护线 M1」；非 Rust / 换日志库选型 → 停。出口：确认走接入线。
2. **取必问项**：宿主项目名（`app_id`，不能写 `EGLC`）、日志目录、版本号来源、保留策略、是否异步队列、是否需要 session / support bundle / MCP。仓库里能读到的自己读，缺关键项一次问完，不猜。出口：Config 值齐。
3. **加依赖**：宿主 `Cargo.toml` 加 `eglc = { git = "https://github.com/ElegantGeek/eglc", branch = "main" }` 或 `path = "<EGLC 目录>"`；要把 `log` 宏接进 diag → `features = ["log-bridge"]`。出口：`cargo build` 通过。
4. **建 Core**：`Core::open(Config { dir, app_id, app_version, ..Config::default() })`；一进程一个 `Core`，跨线程 `Clone`。按需 `install_panic_hook()`、`install_log_bridge()`。`queue_capacity = 0` 同步写（审计不丢）；只有需要把写盘移出关键线程才设 >0 并读 `health()`。出口：Core 可写。
5. **写记录**：审计/业务事实走 `event(action, Phase, message, fields)`，成对操作 `begin` 取 `Op` 再用 `finish_with` / `fail`（drop 自动收尾）；开发诊断走 `diag` / `diag_error`（只存 `error_reason` 分类）；会话归组 `let s = core.start_session("label")`（线程本地，不跨线程）。`fields` 必须是 JSON 对象，不写 token/密码/手机号/证件号/cookie/精确位置，白名单用 `filter_fields`；action 用 `领域.动作`（`app.start`、`file.save`）；event 与 diag 不混流。出口：写入点齐。
6. **读与导出**：应用内 `query(&Query { kind, min_level, max_level, from_ns, to_ns, action_prefix, keyword, session, cursor, limit, order, ..Query::default() })` 取 `Page`，用 `next_cursor` / `has_more` 翻页（`Order::NewestFirst` 用 `rev:` 游标）；`export_default(&q, "<宿主项目名>")` 落 `<dir>/exports/<项目名>-<YYYYMMDD>-<HHMMSS>.jsonl`（同秒自动 `-2` 不覆盖）；诊断面板 `stats()`；支持包 `export_bundle(&q, dir, host)`；清理 `clear(before_ns)`。出口：查询/导出入口可用。
7. **外部只读进程 / MCP**：外部进程不要 `Core::open`（会建 Writer 并 prune），只用 `eglc::query(dir, &q)`、`eglc::export(dir, &q, out)`、`eglc::collect_stats(dir, 0)`；这些函数可直接映射 MCP 工具（triage / query_logs / sessions / stats / share_logs，见仓库 `docs/MCP.md`）；要真搭 MCP server 走 rmcp skill，EGLC 本身不提供 MCP。出口：只读路径不写目录。
8. **验收**：`event("app.start", ...)` 后 `query` 取得到（异步先 `flush`）；`export_default` 返回路径存在且名符合 `<项目名>-<YYYYMMDD>-<HHMMSS>.jsonl`；每行符合 `schema/eglc-log.schema.json`；session 内按 session 查到、session 外为空；`export_bundle` 的 `environment.txt` 不含记录内容；宿主 `cargo test` 通过。出口：全过 → 第 9 步；否则回对应步。
9. **交付**：报依赖写法、Core 构造位置、写入点、查询导出口、MCP 对接方式（若做），并跑一次宿主测试。出口：宿主可独立编译运行。

## 维护线（EGLC 项目两件套：SDK + 本 skill）

- `M1` 取料：读仓库 `Cargo.toml`、`meta/CHANGELOG.md`、`docs/API.md`、`scripts/ci.sh`；确认改 SDK 还是只同步 skill。
- `M2` 改 SDK：逻辑只在 `src/`，示例只转调入口；公开 API 变动同步 `README.md`、`docs/API.md`、`docs/ARCHITECTURE.md`、`docs/MCP.md`、`schema/`、`examples/`、`tests/`；版本改 `Cargo.toml`（版本源）+ `meta/VERSION` + `meta/CHANGELOG.md` + `index.json` + `meta/EGLC.component.json`。
- `M3` 同步 skill：SDK 版本、接口或红线有变 → 按 egs 规范 `EDIT` 本文件并同步仓库副本 `skills/eglc/SKILL.md`，升 `metadata.version` 与 description 的 `V`，只动相关处，不删既有规则。
- `M4` 门禁与发布：`bash scripts/ci.sh` 全绿（fmt / clippy `-D warnings` / default+all-features 测试 / 全部示例 / `cargo doc`）；推 `ElegantGeek/eglc` main；发版与云端 `RELEASE.md`、`versions/<version>/` 走 egr，已发布目录只读不改。

## 红线

- `app_id` 与导出文件名用宿主项目名，不写 `EGLC`；日志正文永远是 JSON Lines（`.jsonl`），`.txt` 只用于校验单或 support 元数据。
- `fields` 不落敏感数据；错误诊断用 `Core::diag_error`，不复制错误消息。
- 外部只读只用 `eglc::query` / `eglc::export` / `eglc::collect_stats`，不调 `Core::open`。
- EGLC 不内置 MCP 服务端、二进制或 feature；MCP 由宿主自建。
- SDK 迭代必须同时过 `M4` 门禁并同步本 skill；两者缺一不算完成。

---
name: eglc
description: "V0.16.3 · 把纯 Rust 日志 SDK EGLC（Elegant Geek Log Core）接进宿主项目并用起来，以及维护 EGLC 自身：依赖接入、Core 配置与日志自动清理、event/diag 写入、session/Op、游标查询、JSONL 导出、support bundle、只读进程接口、log 门面、自建 MCP 对接、SDK 迭代与 skill 同步。触发词：EGLC、接入 EGLC、用 EGLC 写日志、EGLC SDK、eglc 依赖、EGLC 查询导出、EGLC 日志、给项目接日志、升级 EGLC、同步 EGLC skill。仅当涉及 EGLC 的接入、使用或伴随 SDK 迭代的 skill 维护时使用；不用于非 EGLC 日志库选型、通用日志概念问答、单纯给 EGLC 仓库发版打包（走 egr）。"
metadata:
  version: "0.16.3"
  category: "workflow"
  tags: "rust, logging, sdk, eglc, audit, mcp"
  owner: "ElegantGeek"
---

# EGLC — 接入、使用与维护

纯 Rust 嵌入式日志 SDK：`event`（审计）+ `diag`（诊断）双流、分段存储、游标分页、JSONL 导出；默认零依赖、`#![forbid(unsafe_code)]`；无 demo、无平台层。完整签名以仓库 `SDK/docs/API.md` 为准；适配 EGLC SDK 0.16.0。

## 流程（接入线）

1. **判边界**：往 Rust 宿主接/用 EGLC → 第 2 步；改 EGLC 自身源码、发版或同步本 skill → 转「维护线 M1」；非 Rust / 换日志库选型 → 停。出口：接入 → 第 2 步；维护 → M1；停止 → 结束。
2. **取必问项**：`app_id`（用宿主项目名，不能写「EGLC」）、`dir`、`app_version` 来源、日志保留清理策略（**必选**；不确定就沿用默认 `max_files = 8`、`max_total_bytes = 64 MiB`，`max_age_days` 可选）、是否异步队列（`queue_capacity`）、是否需要 session / support bundle / MCP。仓库里能读到的自己读，缺关键项一次问完，不猜。出口：Config 值齐 → 第 3 步。
3. **加依赖**：宿主 `Cargo.toml` 加 `eglc = { path = "<EGLC 仓库>/SDK" }` 或 `eglc = { git = "https://github.com/ElegantGeek/eglc", branch = "main", package = "eglc" }`；要把 `log` 宏接进 diag → `features = ["log-bridge"]`。出口：`cargo build` 通过 → 第 4 步。
4. **建 Core**：`Core::open(Config { dir, app_id, app_version, ..Config::default() })`；一进程一个 `Core`，跨线程 `Clone`。按需 `install_panic_hook()`、`install_log_bridge()`。**日志自动清理必须开启**：`Config::default()` 已含 `max_files = 8` / `max_total_bytes = 64 MiB`，覆盖配置时不得关闭上限；`Core::open` 与分段轮转时自动裁剪旧段，`core.clear(before_ns)` 仅作手动补充。`queue_capacity = 0` 同步写（审计不丢）；只有需要把写盘移出关键线程才设 >0：队列满不阻塞，本次写返回 `WouldBlock` 并计入 `health().dropped`。出口：Core 可写 → 第 5 步。
5. **写记录**：审计/业务事实走 `event(action, Phase, message, fields)`，成对操作 `begin(action, fields)` 取 `Op` 再用 `finish_with` / `fail`（drop 自动写 `end`）；开发诊断走 `diag` / `diag_error`（只存 `reason` 分类）；会话归组 `core.start_session("label")`（线程本地，不跨线程）。`fields` 是 JSON 对象字符串（空串等价 `{}`；导出 / `to_jsonl` 会把合法 JSON 对象压成单行），不写 token/密码/手机号/证件号/cookie/精确位置，按 key 白名单裁剪用 `eglc::filter_fields`（白名单支持 emoji 等代理对键）；action 用 `领域.动作`（`app.start`、`file.save`）；event 与 diag 不混流。出口：写入点齐 → 第 6 步。
6. **读与导出**：应用内 `query(&Query { kind, min_level, max_level, from_ns, to_ns, action_prefix, keyword, session, cursor, limit, order, ..Query::default() })` 取 `Page`，用 `next_cursor` / `has_more` 翻页（`OldestFirst` 游标 `<seg>#<offset>`，`NewestFirst` 游标 `rev:<seg>#<offset>`，兼容旧反序游标；`export` 同样遵守 `Query.order`）；`export_default(&q, "<宿主项目名>")` 落 `<dir>/exports/<项目名>-<YYYYMMDD>-<HHMMSS>.jsonl`（同秒自动 `-2` 不覆盖）；诊断面板 `stats()`；支持包 `export_bundle(&q, dir, host)`；清理 `clear(before_ns)`。出口：查询/导出入口可用 → 第 7 步。
7. **外部只读进程 / MCP**：外部进程只用 `eglc::query(dir, &q)`、`eglc::export(dir, &q, out)`、`eglc::collect_stats(dir, 0)`（不 `Core::open`）；接口 → MCP 工具映射建议（triage / query_logs / sessions / stats / share_logs）见仓库 `SDK/docs/MCP.md`；要真搭 MCP server 走 rmcp skill。出口：只读路径不写目录 → 第 8 步。
8. **验收**：`event("app.start", ...)` 后 `query` 取得到（异步模式 `query` / `stats` / `export` 自带排空，或先 `flush`）；`export_default` 返回路径存在且名符合 `<项目名>-<YYYYMMDD>-<HHMMSS>.jsonl`；每行对照仓库 `SDK/schema/eglc-log.schema.json` 合法；session 内按 session 查到、session 外为空；`export_bundle` 的 `environment.txt` 不含记录内容；写满轮转后旧段被保留策略自动清理（不会无限增长）；宿主 `cargo test` 通过。出口：全过 → 第 9 步；否则回对应步。
9. **交付**：报依赖写法、Core 构造位置、写入点、查询导出口、MCP 对接方式（若做），并跑一次宿主测试。出口：宿主可独立编译运行（结束）。

## 维护线（同一仓库双产物：SDK + 本 skill）

- `M1` **取料**：读 `SDK/Cargo.toml`、`SDK/meta/CHANGELOG.md`、`SDK/docs/API.md`、`SDK/scripts/ci.sh`；定改动范围。出口：改 SDK → M2；只同步 skill → M3。
- `M2` **改 SDK**：逻辑只在 `SDK/src/`，示例只转调入口；公开 API 变动同步 `SDK/README.md`、`SDK/docs/API.md`、`SDK/docs/ARCHITECTURE.md`、`SDK/docs/MCP.md`、`SDK/schema/`、`SDK/examples/`、`SDK/tests/`；版本改 `SDK/Cargo.toml`（版本源，同步 `SDK/Cargo.lock`）+ `SDK/meta/VERSION` + `SDK/meta/CHANGELOG.md`，并同步 `SDK/README.md` / `SDK/docs/` / 根 `README.md` 的 SDK 版本标注；skill 需适配新 SDK → M3。出口：SDK 与文档一致 → M3。
- `M3` **同步 skill**：SDK 版本、接口、目录或红线有变 → 按 egs 规范 `EDIT` 本文件（skill 位于仓库 `skill/eglc/SKILL.md`，与 `SDK/` 同仓库但版本线独立；开发文档为主项目目录 `EGLC-skill开发文档.md`），升 `metadata.version` 与 description 的 `V`，同步 `skill/README.md`、适配的 SDK 版本与开发文档变更记录，只动相关处，不删既有规则。出口：skill、README 与开发文档已同步 → M4。
- `M4` **门禁与发布**：`bash SDK/scripts/ci.sh` 全绿（fmt / clippy `-D warnings` / default+all-features 测试 / 全部示例 / `cargo doc`）；推 `ElegantGeek/eglc` main；发版由仓库根按 egr 双产物（`SDK/` + `skill/`）各按自身版本线走 GitHub Release（同批可共用 Release）并同步 `releases/` 镜像，已发布目录只读不改。出口：main 已推、发布完成。

## 红线

- `app_id` 与导出文件名用宿主项目名，不写「EGLC」；日志正文永远是 JSON Lines（`.jsonl`），`.txt` 只用于校验单或 support 元数据。
- `fields` 不落敏感数据；错误诊断用 `Core::diag_error`，不复制错误消息。
- 接入默认必须启用日志自动清理：`max_files` 用合理上限且 `max_total_bytes > 0`（`max_age_days` 可选），禁止把清理全部关闭导致日志无限累加。
- 外部只读不调 `Core::open`（会建 Writer 并 prune）。
- EGLC 不内置 MCP 服务端、二进制或 feature；MCP 由宿主自建。
- SDK 迭代必须同时过 `M4` 门禁并同步本 skill；两者缺一不算完成。

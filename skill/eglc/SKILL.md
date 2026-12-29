---
name: eglc
description: "V0.19.0 · 把纯 Rust 全能日志 SDK EGLC（Elegant Geek Log Core）接进宿主项目并用起来，以及维护 EGLC 自身：依赖接入、Rust/Android-JNI 宿主接入边界、Core 配置与日志自动清理、统一级别写入、target/级别/关键字游标查询、JSONL 导出、只读进程接口、panic-hook 与 log-bridge、自建 MCP 对接、eglc-dev 维护检查与副本同步、SDK 迭代与 skill 同步。触发词：EGLC、接入 EGLC、用 EGLC 写日志、EGLC SDK、eglc 依赖、EGLC 查询导出、EGLC 日志、给项目接日志、升级 EGLC、同步 EGLC skill。仅当涉及 EGLC 的接入、使用或伴随 SDK 迭代的 skill 维护时使用；不用于非 EGLC 日志库选型、通用日志概念问答、单纯给 EGLC 仓库发版打包（走 egr）。"
metadata:
  version: "0.19.0"
  category: "workflow"
  tags: "rust, logging, sdk, eglc, mcp"
  owner: "ElegantGeek"
---

# EGLC — 接入、使用与维护

纯 Rust 嵌入式全能日志 SDK：统一结构化记录（级别/target/message/fields/源位置/线程）、分段存储、游标分页、JSONL 导出；默认零依赖、`#![forbid(unsafe_code)]`；无 demo、无平台层。完整签名以仓库 `SDK/docs/API.md` 为准；适配 EGLC SDK 0.17.0。

## 流程（接入线）

1. **判边界**：往 Rust 宿主接/用 EGLC → 第 2 步；Android/JNI 等非 Rust 宿主 → 读「非 Rust 宿主」后按 2–9 步接入桥 crate；改 EGLC 自身源码或同步本 skill（含随 SDK 迭代发版）→ 转「维护线 M1」；单纯给 EGLC 仓库发版打包 → 走 egr，停；换非 EGLC 日志库选型 → 停。出口：接入 → 第 2 步；Android/JNI → 读边界后第 2 步；维护 → M1；停止 → 结束。
2. **取必问项**：`app_id`（宿主项目名，不能写「EGLC」）、`dir`、最低级别 `min_level`、日志保留清理策略（**必选**；不确定就沿用 `Config::default()` 的自动清理默认值，`max_age_days` 可选）、是否异步队列（`queue_capacity`）、导出路径由哪个流程决定、是否需要 `panic-hook` / `log-bridge` / MCP。仓库能读到的自己读，缺关键项一次问完，不猜。出口：Config 值齐 → 第 3 步。
3. **加依赖**：宿主 `Cargo.toml` 加 `eglc = { path = "<EGLC 仓库>/SDK" }` 或 `eglc = { git = "https://github.com/ElegantGeek/eglc", branch = "main", package = "eglc" }`；需要 `log` 宏或 panic 捕获加 `features = ["log-bridge"]` / `["panic-hook"]`。出口：`cargo build` 通过 → 第 4 步。
4. **建 Core**：`Core::open(Config { dir, app_id, min_level, ..Config::default() })`；一进程一个 `Core`，跨线程 `Clone`。按需 `install_panic_hook()`（feature `panic-hook`）、`install_log_bridge()`（feature `log-bridge`）。**日志自动清理必须开启**：`Config::default()` 已含 `max_files = 8` / `max_total_bytes = 64 MiB`，覆盖配置时不得关闭上限；`Core::open` 与分段轮转时自动裁剪旧段，`core.clear(before_ns)` 仅作手动补充。`queue_capacity = 0` 同步写；只有需要把写盘移出关键线程才设 >0：队列满不阻塞，本次写返回 `WouldBlock` 并计入 `health().dropped`。出口：Core 可写 → 第 5 步。
5. **写记录**：统一走 `core.log(level, target, message, fields)` 或 `trace`/`debug`/`info`/`warn`/`error`/`fatal`；target 用点分短名（`app`、`net.retry`、`storage`），message 一行说明，`fields` 是 JSON 对象字符串（空串等价 `{}`；合法对象输出压成单行，非法包装为 `_raw`）。不写 token/密码/手机号/证件号/cookie/精确位置——SDK 不做裁剪/脱敏/错误分类，由宿主写入前处理；需要关联信息时自行放进 `fields`。无 session/Op/support bundle。出口：写入点齐 → 第 6 步。
6. **读与导出**：应用内 `query(&Query { min_level, max_level, from_ns, to_ns, target_prefix, keyword, cursor, limit, order, ..Query::default() })` 取 `Page`；翻页以 `has_more` 为准（最末页 `next_cursor` 可能非空，不要用游标非空判断继续），用 `next_cursor` 翻页（`OldestFirst` 游标 `<seg>#<offset>`；`NewestFirst` 游标 `rev:<seg>#<offset>`，兼容旧反序游标）；导出由宿主指定路径且父目录须已存在：`core.export(&q, out_path)` 创建/截断，`export_new(dir, &q, out_path)` 原子占名；`export` 忽略 `limit` / `cursor`，按 `Query.order` 全量导出匹配项；`Page::to_jsonl()` / `Record::to_json_line()` 同编码内存文本；诊断面板 `stats()`；清理 `clear(before_ns)` 返回删除的分段数（非记录数），0 清空全部（含活跃段）。SDK 不内置 `<项目名>-<时间>.jsonl` 命名。出口：查询/导出入口可用 → 第 7 步。
7. **外部只读进程 / MCP**：外部进程只用 `eglc::query(dir, &q)`、`eglc::export(dir, &q, out)`、`eglc::export_new(dir, &q, out)`、`eglc::collect_stats(dir, 0)`、`eglc::now_ns()`；接口 → MCP 工具映射建议（triage / query_logs / stats / share_logs）见仓库 `SDK/docs/MCP.md`；要真搭 MCP server 走 rmcp skill。出口：只读路径不写目录 → 第 8 步。
8. **验收**：写入各基本级别（trace/debug/info/warn/error/fatal）后 `query` 能按 `min_level` / `target_prefix` / `keyword` / 时间过滤取到（异步模式 `query` / `stats` / `export` 自带排空，或先 `flush`）；`Page::to_jsonl()` 与 `export` 文件逐字节一致；每行对照仓库 `SDK/schema/eglc-log.schema.json` 合法；`export` 返回条数与路径正确，`export_new` 遇已存在路径报错；写满轮转后旧段被保留策略自动清理（不会无限增长）；启用异步时 `health().queued` 归零；宿主 `cargo test` 通过。出口：全过 → 第 9 步；否则回对应步。
9. **交付**：报依赖写法、Core 构造位置、写入点、查询导出路径、MCP 对接方式（若做），并跑一次宿主测试。出口：宿主可独立编译运行（结束）。

## 非 Rust 宿主（Android/JNI）

- EGLC 无官方 JNI/Kotlin 绑定：自建 Rust `cdylib` 桥 crate（如 `eglc-jni`，依赖 `eglc`），桥内按第 2–8 步使用 `Core`；`cargo ndk -t <abi> --manifest-path <bridge>/Cargo.toml build --release` 产物放 `jniLibs/<abi>/`，Kotlin `external fun` 与导出符号逐一对齐。
- 最小桥清单：全局 `Core` 句柄注册表（防跨线程/重复 close 与句柄泄漏）、所有 `extern "C"` 入口 `catch_unwind` 并转 Java 异常或错误文本、写入/导出/关闭前 `flush`、`Query` / `Page` JSON 与 Rust 结构显式转换并处理 `has_more` 与末页游标、线程安全与错误映射。

## 维护线（同一仓库双产物：SDK + 本 skill）

- `M1` **取料**：读 `SDK/Cargo.toml`、`SDK/meta/CHANGELOG.md`、`SDK/docs/API.md`、`SDK/scripts/ci.sh`；定改动范围。出口：改 SDK → M2；只同步 skill → M3。
- `M2` **改 SDK**：逻辑只在 `SDK/src/` 与 `SDK/components/`（`eglc-core` / `eglc-storage` / `eglc-query` / `eglc-export`），示例只转调入口；改完先跑 `eglc-dev check`（仓库 `tools/eglc-dev/`，PATH 命令；校验版本/文档/副本/egs-lint）；公开 API 变动同步 `SDK/README.md`、`SDK/docs/API.md`、`SDK/docs/ARCHITECTURE.md`、`SDK/docs/MCP.md`、`SDK/docs/LOGGING.md`、`SDK/docs/FORMAT.md`、`SDK/schema/`、`SDK/examples/`、`SDK/tests/`；版本改 `SDK/Cargo.toml`（版本源，同步根 `Cargo.lock`、`SDK/meta/VERSION`、`SDK/meta/CHANGELOG.md`、示例 manifest）并同步 `SDK/README.md` / `SDK/docs/` / 根 `README.md` 的 SDK 版本标注；skill 需适配新 SDK → M3。出口：SDK 与文档一致 → M3。
- `M3` **同步 skill**：SDK 版本、接口、目录或红线有变 → 按 egs 规范 `EDIT` 本文件（skill 位于仓库 `skill/eglc/SKILL.md`，与 `SDK/` 同仓库但版本线独立），升 `metadata.version` 与 description 的 `V`，同步仓库 `skill/README.md`、用户技能目录副本（`eglc-dev sync-skill`）与主项目目录 `EGLC-skill开发文档.md` 的适配版本/检查表/变更记录，只动相关处，不删既有规则。出口：skill、README 与开发文档已同步 → M4。
- `M4` **门禁与发布**：`eglc-dev check --ci` 与 `egs-lint` 全绿（内含 `bash SDK/scripts/ci.sh`：fmt / clippy `-D warnings` / default+all-features 测试 / 全部示例 / `cargo doc`）；推 `ElegantGeek/eglc` main；需发版时，由仓库根按 egr 双产物（`SDK/` + `skill/`）各按自身版本线走 GitHub Release（同批可共用 Release）并同步 `releases/` 镜像，已发布目录只读不改。出口：main 已推；需发版时发布完成。

## 红线

- 日志正文永远是 JSON Lines（`.jsonl`）；导出路径由宿主指定，SDK 不内置命名策略；`app_id` 用宿主项目名，不写「EGLC」；`.txt` 只用于校验单等非日志文件。
- 调用方写入前避免把敏感数据放进 `fields` / `message`；SDK 不做字段裁剪、脱敏或错误分类。
- 接入默认必须启用日志自动清理：`max_files` 用合理上限且 `max_total_bytes > 0`（`max_age_days` 可选），禁止把清理全部关闭导致日志无限累加。
- 外部只读不调 `Core::open`（会建 Writer 并 prune）。
- 非 Rust 宿主通过自建 JNI/FFI 桥接入；桥内 FFI 入口必须 `catch_unwind`，句柄注册表管理生命周期。
- EGLC 不内置 MCP 服务端、二进制或 feature；MCP 由宿主自建。
- SDK 迭代必须同时过 `M4` 门禁并同步本 skill；两者缺一不算完成。

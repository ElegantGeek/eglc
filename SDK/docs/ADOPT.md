# 把 EGLC 接进宿主项目

## 必问项（一次问完）

1. 宿主项目名是什么？用于 `Config.app_id`（进入分段文件名，不能用 `EGLC`）。
2. 宿主日志目录是什么？EGLC 的 `Config.dir` 必须指向宿主自己的可写目录。
3. 宿主最低记录级别是什么（`min_level`，默认 `info`）？
4. 需要保留多少分段、按天清理还是总字节预算（`max_files` / `max_age_days` / `max_total_bytes`）？
5. 是否需要把写盘移出 UI 线程？需要时设置 `queue_capacity > 0`；队列满时写入返回 `WouldBlock`，并按 `health().dropped` 计数，宿主需决定是否提示或重试。
6. 是否需要 panic 捕获（feature `panic-hook` + `install_panic_hook`）或接入第三方 `log` 宏（feature `log-bridge`）？
7. 导出路径由宿主的哪个流程决定（`export` 指定完整路径，或 `export_new` 原子占名）？
8. 宿主是否要把日志接口接到自己的 MCP？需要时按 `docs/MCP.md` 用 `query` / `stats` / `export` / `Page::to_jsonl` 自行包装。
9. 组件来源是本地目录还是仓库链接？用于给宿主记录依赖地址。

## 接入分层：按需接

EGLC 保留完整能力，但不等于宿主必须把每个能力都接进去。接入从最小层开始，按宿主真实需求加：

| 层 | 能力 | 什么时候接 |
|---|---|---|
| 最小接入（所有宿主） | `open` / `info` 等写入 / `export` / 生命周期结束 `flush` | 任何宿主都要有日志写入与导出 |
| 常用接入 | `query` / `clear` / 级别筛选 | 宿主需要在应用内查看日志、让用户清理 |
| 按需接入 | `health` / `flush` | 只有启用异步队列时才需要关注排队、丢弃和写失败 |
| 按需接入 | `stats` | 宿主有诊断面板或支持信息页 |
| 按需接入 | `panic-hook` / `log-bridge` feature | 需要捕获 panic 或接第三方 `log` 宏 |
| 按需接入 | 自建 MCP 工具 | 已经有 MCP 通道、需要让 AI 现场读日志时，用 `query` / `stats` / `export` / `Page::to_jsonl` 自己包成工具（见 `docs/MCP.md`） |

判断规则：宿主没有对应 UI、没有对应生命周期、没有对应支持流程，就不接。接口存在不等于宿主必须全部接上。

## 拿不到时

- 留空并说明降级行为：默认 `app_id = "app"`、`dir = "logs"`、`min_level = info`。
- 让 AI 向用户补问宿主名、日志目录和最低级别，不要猜。

## 接入步骤

1. 读 `meta/identity.json`，确认作者、域名与命名空间。
2. 按 `SDK/meta/AGENTS.md` 的读序读完；若从发布包接入，解压源码包后同样从 `SDK/README.md` 与 `SDK/meta/AGENTS.md` 开始。
3. 宿主 `Cargo.toml` 加路径或 git 依赖：`eglc = { path = "<仓库目录>/SDK" }` 或 `eglc = { git = "https://github.com/ElegantGeek/eglc", branch = "main", package = "eglc" }`。
4. 照 `examples/minimal/` 接，保留一套实现；宿主自行决定界面、导出后的分享方式和是否接 MCP。
5. 运行 `cargo build`、`cargo test`，或 `bash scripts/ci.sh` 跑完整门禁。

## 验收

- 写入 `info` / `warn` / `error` 后，`query` 能按 `min_level` / `target_prefix` / `keyword` 过滤取到；异步模式先 `flush`。
- `Page::to_jsonl()` 与 `export` 写出的 `.jsonl` 字节一致；JSONL 每行符合 `schema/eglc-log.schema.json`。
- 日志正文是 JSON Lines，不是 `.txt`；导出路径由宿主提供。
- 启用 `queue_capacity > 0` 时，`health()` 的 `queued` 最终归零、`dropped`/`failed_writes` 可观测。
- 删除组件目录后宿主无法编译，证明逻辑确实来自组件而不是复制到宿主。

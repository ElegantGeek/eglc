# 把 EGLC 接进宿主项目

## 必问项（一次问完）

1. 宿主项目名是什么？用于 `Config.app_id` 和导出文件名 `<项目名>-<YYYYMMDD>-<HHMMSS>.jsonl`，不能用 `EGLC`。导出必须是 JSON Lines；`.txt` 只能是 support 元数据或历史文件，不能作为日志导出格式。
2. 宿主日志目录是什么？EGLC 的 `Config.dir` 必须指向宿主自己的可写目录。
3. 宿主的应用版本号写在哪个文件、哪个字段？
4. 宿主是否需要诊断流、最低诊断级别和保留天数？是否需要 `max_total_bytes` 总预算？
5. 宿主是否需要把写盘移出 UI 线程？需要时设置 `queue_capacity > 0`；队列满时写入返回 `WouldBlock`，并按 `health().dropped` 计数，宿主需决定是否提示或重试。
6. 宿主是否需要问题会话（`start_session`）和 support bundle（`export_bundle`）？
7. 导出目录用默认 `<Config.dir>/exports`，还是宿主指定目录？
8. 宿主是否要把日志接口接到自己的 MCP？需要时按 `docs/MCP.md` 用 `query` / `stats` / `export` / `Page::to_jsonl` 自行包装。
9. 组件来源是本地目录还是仓库链接？用于给宿主记录依赖地址。

## 接入分层：按需接

EGLC 保留完整能力，但不等于宿主必须把每个能力都接进去。接入从最小层开始，按宿主真实需求加：

| 层 | 能力 | 什么时候接 |
|---|---|---|
| 最小接入（所有宿主） | `open` / 一种写入（event 或 diag）/ `export` / `close` | 任何宿主都要有日志写入、JSONL 导出和生命周期释放 |
| 常用接入 | `query` / `clear` / `begin`+`end` | 宿主需要在应用内查看日志、让用户清理、或记录成对操作 |
| 按需接入 | `session` | 需要把一次操作或一次问题现场归组 |
| 按需接入 | `health` / `flush` | 只有启用异步队列时才需要关注排队、丢弃和写失败 |
| 按需接入 | `environment` / `stats` | 宿主有诊断面板或支持信息页 |
| 按需接入 | `export_bundle` | 宿主需要生成客服/支持包；`environment.txt` / `scope.txt` 不是日志正文 |
| 按需接入 | 自建 MCP 工具 | 已经有 MCP 通道、需要让 AI 现场读日志时，用 `query` / `stats` / `export` / `Page::to_jsonl` 自己包成工具（见 `docs/MCP.md`） |

判断规则：宿主没有对应 UI、没有对应生命周期、没有对应支持流程，就不接。接口存在不等于宿主必须全部接上。

## 拿不到时

- 留空并说明降级行为：默认 `app_id = "app"`、`dir = "logs"`、`min_diag_level = info`。
- 让 AI 向用户补问宿主名、日志目录和版本字段，不要猜。

## 接入步骤

1. 读 `meta/identity.json`，确认作者、域名与命名空间。
2. 按 `SDK/meta/AGENTS.md` 的读序读完；若从发布包接入，解压源码包后同样从 `SDK/README.md` 与 `SDK/meta/AGENTS.md` 开始。
3. 宿主 `Cargo.toml` 加路径或 git 依赖：`eglc = { path = "<仓库目录>/SDK" }` 或 `eglc = { git = "https://github.com/ElegantGeek/eglc", branch = "main", package = "eglc" }`。
4. 照 `examples/minimal/` 接，保留一套实现；宿主自行决定界面、导出后的分享方式和是否接 MCP。
5. 运行 `cargo build`、`cargo test`，或 `bash scripts/ci.sh` 跑完整门禁。

## 验收

- 记录 `app.start` 后，`query` 能取到；异步模式先 `flush`。
- 会话内的记录 `query` 按 `session` 能取到，session 外记录为空。
- `export_bundle` 生成的 `environment.txt` 不含记录内容，`scope.txt` 不含关键字原文。
- `export_default` 生成的路径存在，文件名严格为 `<项目名>-<YYYYMMDD>-<HHMMSS>.jsonl`，以 `.jsonl` 结尾。
- 日志正文是 JSON Lines，不是 `.txt`；`.txt` 只允许出现在校验单或 support 元数据。
- JSONL 每行符合 `schema/eglc-log.schema.json`。
- 删除组件目录后宿主无法编译，证明逻辑确实来自组件而不是复制到宿主。

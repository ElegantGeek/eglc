# EGLC 与 MCP 对接

EGLC 本身**不是** MCP 服务，也不带 MCP 服务端、二进制或 feature。它只是一个纯 Rust 日志库；日志写出、查询、导出、统计每个都是普通 Rust 接口，宿主（或宿主自己起的一个只读本地进程）按需把它们包装成自己的 MCP 工具即可。

## 接口 → 常见 MCP 工具映射

下面是一份建议映射，不是固定协议。工具名、参数、返回格式由宿主的 MCP 服务自己定义。

| 常见工具 | 直接用 EGLC 的接口 | 说明 |
|---|---|---|
| `triage` | `Core::query(Query { order: Order::NewestFirst, limit, .. })` + `Core::stats()` + `Core::health()` | 取最新 fatal/error 记录及其 `session`；`stats` 给出时间覆盖范围 |
| `query_logs` | `Core::query(&q)` | `Query` 的 `kind` / `min_level` / `max_level` / `from_ns` / `to_ns` / `action_prefix` / `keyword` / `session` / `cursor` / `limit` / `order` 一一对应；`Page::to_json()` 可直接作为返回体，`next_cursor` 原样透传即可分页 |
| `sessions` | `Core::query(...)`，按 `Record.session` 聚合 | 统计每个 session 的记录数、错误数（`Record.level >= Level::Error`）、起止时间 |
| `stats` | `Core::stats()` | 记录数、字节数、分段数、时间范围 |
| `share_logs` | `Core::query(...)` + `Page::to_jsonl()`；或 `Core::export_default()` 落盘 | `Page::to_jsonl()` 返回与导出文件完全相同的 JSONL 文本，可直接放进工具结果；`Record::to_json_line()` 输出单行 |

## 只读进程注意事项

- 如果 MCP 服务跑在宿主进程之外，不要对宿主的日志目录调用 `Core::open`：它会创建 Writer 并执行保留策略（prune）。用只读入口：
  - `eglc::query(dir, &q)` 直接读目录，返回 `io::Result<Page>`；
  - `eglc::export(dir, &q, out_path)` 流式导出 JSONL；
  - `eglc::collect_stats(dir, 0)` 取统计；
  - `eglc::export_file_name(host, ts_ns, tz_offset_min)` 生成标准文件名。
- 进程内的 `health()`（队列深度、丢弃计数、写失败）是 `Core` 的内存状态，外部进程拿不到。
- 宿主进程内直接包工具时用 `Core` 的方法即可。

## 边界

- 截断策略由宿主自己的 MCP 工具决定；EGLC 的 `Record` 里 `message` / `fields` 是原始内容，没有做截断。
- 导出和 `to_jsonl()` 都只输出 JSON Lines，每行一个合法 JSON 对象，与 `schema/eglc-log.schema.json` 一致。
- 传输层（stdio / HTTP / SSE）、鉴权、工具描述全部由宿主的 MCP 服务负责，EGLC 不参与。

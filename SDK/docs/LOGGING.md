# 日志写法建议

EGLC 只提供存储与查询能力；记录什么由宿主决定。下面是对宿主项目的建议规范。

## 级别

| 级别 | 用途 |
|---|---|
| `trace` / `debug` | 开发期细节、缓存命中、渲染耗时 |
| `info` | 正常关键节点：启动完成、页面打开、任务完成 |
| `warn` | 可恢复异常、重试、降级 |
| `error` | 请求失败、关键步骤失败 |
| `fatal` | 不可恢复错误；panic hook 写此级别 |

`Config.min_level` 是打开时门槛，`Core::set_min_level` 可在运行期调整。

## target

用点分短名标识子系统/模块，全小写：`app`、`net`、`storage`、`net.retry`。同一 target 在不同平台保持同名；人名、文件名、id 放 `fields`。`Query.target_prefix` 按前缀筛选整个子系统（例如 `net.`）。

## message

一行可读说明，写事实与关键结果，不把整个 JSON 对象塞进 message。结构化数据放 `fields`。

## fields

必须是 JSON 对象字符串（没有额外字段时传 `"{}"`），键用小写下划线。常用类型：字符串标识、整数计数、`_ms` 耗时、`_bytes` 大小、布尔、错误分类。

宿主应避免把手机号、身份证、银行卡、token、cookie、明文密码、精确位置写入 `message` 或 `fields`；EGLC 不做字段裁剪或脱敏，需要时由宿主在调用前自行过滤。记录错误时建议只写稳定分类（如 `{"reason":"timed_out"}`），不直接复制可能含敏感信息的错误文本。

## 示例

```rust
core.info("app", "cold start", r#"{"version":"1.0"}"#)?;
core.warn("net", "slow request", r#"{"ms":1200,"attempt":2}"#)?;
core.error("storage", "write failed", r#"{"reason":"permission_denied"}"#)?;
```

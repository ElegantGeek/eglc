# JSONL 导出

EGLC 只负责把记录按统一编码写成 **JSON Lines**：UTF-8、无 BOM、LF，每行一个合法 JSON 对象。导出路径与文件名由宿主决定，SDK 不内置命名策略。

## 接口

```rust
use eglc::Query;

// 创建/截断目标文件，按查询顺序流式写出匹配记录，返回条数。
let count = core.export(&Query::default(), std::path::Path::new("/tmp/logs/export.jsonl"))?;

// 目标文件必须不存在（create_new 原子占名），并发导出时由调用方挑选路径。
let count = eglc::export_new(core.dir(), &Query::default(), std::path::Path::new("/tmp/logs/new.jsonl"))?;
```

- 查询条件（`min_level` / `max_level` / 时间区间 / `target_prefix` / `keyword`）与 `order` 对导出同样生效。
- `Query.cursor` 与 `limit` 只用于 `query` 翻页，`export` 始终写出全部匹配记录。
- 内存文本用 `Page::to_jsonl()` 或逐条 `Record::to_json_line()`，与导出文件逐字节一致。

## 行格式

每行字段固定：`seq`、`ts_ns`、`ts`、`level`、`target`、`message`、`fields`、`file`、`line`、`thread`。

- `fields` 是合法 JSON 对象时压缩为单行（对象内字符串中的 `\n` 等转义保持原样）；非法对象会包装为 `{"_raw":"<原始文本>"}`，保证每条记录仍占一行且整行合法。
- 定义见 `schema/eglc-log.schema.json`。

## 宿主拿到文件之后

EGLC 不提供 UI，也不依赖任何平台 API：宿主拿到导出路径/内容后自行决定命名、展示、分享、上传或复制文本。

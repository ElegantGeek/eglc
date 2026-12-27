# EGLC SDK v0.17.0 更新说明

发布日期：2026-12-27
产物：Rust SDK crate `eglc`（适配配套 skill 0.18.2）。

## 改动

- 精简为通用 Rust 日志 SDK：组件收敛为 `eglc-core` / `eglc-storage` / `eglc-query` / `eglc-export` 四个组件加 `eglc` 门面。
- 记录模型统一为 `Record { seq, ts_ns, level, target, message, fields, file, line, thread_id }`；移除 `Kind` / `Phase` / `Session` / `Op` / `duration_ns`。
- 写入 API 收敛为 `Core::log(level, target, message, fields)` 与 `trace` / `debug` / `info` / `warn` / `error` / `fatal`；新增 `Config.min_level` 与 `Query.target_prefix`。
- 导出路径由宿主指定：`export` 创建/截断，`export_new` 用 `create_new` 原子占名；移除 `export_default` / `export_named` / 固定命名与 `SupportBundle` / `filter_fields` / `error_reason`。
- `panic-hook` 拆为可选 feature；`log-bridge` 继续保留为可选 feature。
- 保留旧 `.lgc` 分段读取兼容（v1 与 0.16 的 v2 帧跳过旧 session 字节）。
- 文档补充 `clear(before_ns)` 返回删除的分段文件数（非记录数）、`export` 忽略 `limit` / `cursor` 且父目录须已存在等边界语义。

## 产物

- `EG-eglc-SDK-Source-v0.17.0.tar.gz`：87601 字节；SHA-256 `bf3f9f1cdf63c4a80b4601e0c00df0f84fd4479d0793d3ab3e220c212f9a59d6`；解压单一根目录 `eglc/`（SDK 全部源码与文档）。
- 校验单：`EG-eglc-SDK-SHA256SUMS-v0.17.0.txt`（覆盖 Source 与 CHANGELOG 共 2 行）。

## 验证

- `bash SDK/scripts/ci.sh` 全绿：fmt、clippy `-D warnings`、默认与全特性测试、全部示例、`cargo doc`。
- 源码包自检：顶层仅 `eglc/`；不含 `RELEASE.md`、`.egr-cloud.json`、`target/`、`dist/`、日志与凭据。
- 校验单回读：`sha256sum -c` 通过。
- 未验证：未在真实 Android arm64 设备上运行 JNI 桥接；只在宿主 JNI 冒烟与 JVM 单测记录中验证。
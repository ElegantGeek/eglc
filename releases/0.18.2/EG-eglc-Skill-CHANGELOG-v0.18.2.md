# EGLC Skill v0.18.2 更新说明

发布日期：2026-12-27
产物：EGLC skill（`eglc`），适配 EGLC SDK 0.17.0。

## 改动

- 0.17.0：接入说明适配统一 `core.log` / 级别便捷方法、`Config.min_level`、`Query.target_prefix`、宿主指定路径的 `export` / `export_new`、四组件布局与 `panic-hook` / `log-bridge` feature；移除旧 `event` / `diag` / `session` / `Op` / `export_default` / `support bundle` 口径。
- 0.18.0：新增 Android/JNI 等非 Rust 宿主接入边界与最小桥清单（`cdylib`、`cargo ndk`、`jniLibs/<abi>/`、句柄注册表、`catch_unwind`、`flush`、JSON 转换、线程安全）；第 6 步补翻页以 `has_more` 为准、`export` 忽略 `limit` / `cursor` 且父目录须已存在、`clear` 返回删除分段数（非记录数）。
- 0.18.1：移除过期 `SDK/Cargo.lock`；维护线 M2 改为同步根 `Cargo.lock`，同步版本引用。
- 0.18.2：EGS TR 发现第 1 步将「发版」无条件导向 M1，与 description 排除「单纯给 EGLC 仓库发版打包（走 egr）」冲突；维护线仅处理改 SDK 或同步 skill（含随 SDK 迭代发版），单纯发版明确走 egr 停止。

## 产物

- `EG-eglc-Skill-Source-v0.18.2.tar.gz`：6049 字节；SHA-256 `0d800f97cd6d9e962539c43e4f465b96dc03924966d3b85161516d323ca537d5`；解压单一根目录 `eglc-skill/`（含 `README.md`、`eglc/SKILL.md`）。
- 校验单：`EG-eglc-Skill-SHA256SUMS-v0.18.2.txt`（覆盖 Source 与 CHANGELOG 共 2 行）。

## 验证

- `egs-lint 0.3.0`（spec EGS 4.0.0）：H1–H7 全 PASS；正文 47 行 / 非空 28 行；9 步均含出口；description 394 字。
- TR 3 条有/无 skill 对比：Rust 接入通过；Android/JNI 边界通过；单纯发版边界修复后通过。
- 三份技能副本（仓库 / 用户技能目录 / CLI 技能副本）内容一致。
- `bash SDK/scripts/ci.sh` 全绿。
- 源码包自检：顶层仅 `eglc-skill/`；不含 `RELEASE.md`、`.egr-cloud.json`、凭据。
- 校验单回读：`sha256sum -c` 通过。
- 未验证：无。
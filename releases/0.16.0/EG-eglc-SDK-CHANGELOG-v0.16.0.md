# EGLC SDK v0.16.0 更新说明

发布日期：2026-12-21
产物：Rust SDK crate `eglc`，与 EGLC skill 统一版本 `0.16.0`。

## 改动

- 双产物仓库结构：根 `README.md` 为仓库首页（SDK + skill 入口）；SDK 源码、文档、示例、schema、脚本、元数据迁入 `SDK/`；`skill/` 为技能产物目录。
- 根 `Cargo.toml` 改为 Cargo workspace（成员 `SDK`）；SDK crate 可通过 git 依赖仓库根（`package = "eglc"`）或以 `path = "<仓库>/SDK"` 路径依赖接入宿主。
- 版本号 0.15.2 → 0.16.0：同步 `SDK/Cargo.toml`、`SDK/Cargo.lock`、`SDK/meta/VERSION`、`SDK/README.md`、`SDK/docs/API.md`、示例清单与锁文件；SDK 与 skill 共用同一版本线。
- SDK 文档路径与接入说明适配 `SDK/` 子目录；运行时代码行为不变（`filter_fields` 代理对修复保留自 0.15.2）。

## 产物

- `EG-eglc-SDK-Source-v0.16.0.tar.gz`：97777 字节；SHA-256 `e4cc3ebd8a3bb288ca33dc75946cee11236624a68daedd272a1d8610215995e5`；解压单一根目录 `eglc/`（SDK 全部源码与文档）。
- 校验单：`EG-eglc-SDK-SHA256SUMS-v0.16.0.txt`（覆盖 Source 与 CHANGELOG 共 2 行）。

## 验证

- `bash SDK/scripts/ci.sh` 全绿：fmt、clippy `-D warnings`、默认与全特性测试（47 单测 + 1 log_bridge + 2 sdk_flow + 1 doctest）、全部示例、`cargo doc`。
- 宿主 path 依赖与 git 依赖 `cargo check` 均通过（git 依赖使用 `package = "eglc"`）。
- 源码包自检：顶层仅 `eglc/`；不含 `RELEASE.md`、`.egr-cloud.json`、`target/`、`dist/`、日志与私有云凭据。
- 校验单回读：`sha256sum -c` 通过。
- 未验证：未在外部真实宿主业务中做长时间运行验证；本轮私有云迁移暂缓（未向 WebDAV 上传或修改文件）。
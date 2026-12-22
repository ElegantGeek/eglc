# EGLC Skill v0.16.0 更新说明

发布日期：2026-12-21
产物：EGLC skill（`eglc`），适配 EGLC SDK 0.16.0。

## 改动

- 双产物重构：skill 正文迁入仓库 `skill/eglc/SKILL.md`，新增 skill 产物说明 `skill/README.md`。
- 版本统一：与 SDK 共用同一版本线，版本号由 `1.2.0` 改为 `0.16.0`；`description` 的 `V0.16.0` 与 `metadata.version` 一致，不再单独使用 1.x。
- 适配 SDK 0.16.0：文档路径更新为 `SDK/docs/API.md`、`SDK/docs/MCP.md`、`SDK/schema/eglc-log.schema.json`、`SDK/scripts/ci.sh`；依赖推荐写法更新为 `path = "<EGLC 仓库>/SDK"` 或 `git = "https://github.com/ElegantGeek/eglc", branch = "main", package = "eglc"`；维护线 M1–M4 改为同仓库双产物、同一 GitHub Release 发布。SDK 接口无变化。

## 产物

- `EG-eglc-Skill-Source-v0.16.0.tar.gz`：4905 字节；SHA-256 `443e747221678f6164c851e837a017fa64ba426c26e3cf9d3cbfd9b683911780`；解压单一根目录 `eglc-skill/`（含 `README.md`、`eglc/SKILL.md`）。
- 校验单：`EG-eglc-Skill-SHA256SUMS-v0.16.0.txt`（覆盖 Source 与 CHANGELOG 共 2 行）。

## 验证

- 静态自检：frontmatter 可解析、`name=eglc`、`description` 以 `V0.16.0 ·` 开头、`metadata.version="0.16.0"` 一致；正文 40 行（≤60）；三处副本（仓库 / 主副本 / CLI 副本）内容一致。
- 源码包自检：顶层仅 `eglc-skill/`；不含 `RELEASE.md`、`.egr-cloud.json`、私有云凭据。
- 校验单回读：`sha256sum -c` 通过。
- 未验证：未做有/无 skill 的运行时对比试跑（纯文本同步，标注「未试跑」）；本轮按要求不 commit / push / tag / 建 Release，不触碰私有云。

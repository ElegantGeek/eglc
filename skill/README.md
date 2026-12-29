# EGLC Skill · `eglc`

> 面向 AI 工作模式的 EGLC 技能：把 Rust 日志 SDK **EGLC**（Elegant Geek Log Core）接进宿主项目，或在 SDK 迭代时同步技能自身。

本目录是 EGLC 仓库两个产物之一（另一个是 [`../SDK/`](../SDK/README.md)）。两者版本线独立；skill 当前版本：**0.19.0**，适配 **EGLC SDK 0.17.0**。

## 是什么

- 单一技能文件：[`eglc/SKILL.md`](eglc/SKILL.md)，按 EGS 规范编写（单文件、frontmatter 规范字段、流程每步带出口）。
- 覆盖两条线：
  - **接入线 1–9 步**：判边界 → 取必问项 → 加依赖 → 建 `Core` → 统一 `log` / 级别便捷写入 → 游标查询与 JSONL 导出 → 外部只读 / MCP → 验收 → 交付。
  - **维护线 M1–M4**：取料 → 改 SDK（`eglc-core` / `eglc-storage` / `eglc-query` / `eglc-export`）→ 同步 skill 与开发文档 → 跑 `SDK/scripts/ci.sh` 门禁并按 egr 发版。
- 配套维护 CLI：`tools/eglc-dev/eglc-dev` 提供 `eglc-dev check [--ci]` 与 `eglc-dev sync-skill`，固定校验版本/文档/锁文件/技能副本并同步副本。
- 默认强制启用日志自动清理：`max_files` / `max_total_bytes` 必须有上限（SDK 默认 8 段 / 64 MiB），轮转和重开时自动裁剪旧段，避免日志无限累加。
- 非 Rust 宿主边界：Android/JNI 等宿主需自建 Rust `cdylib` 桥；skill 给出最小 JNI 桥清单（句柄注册表、`catch_unwind`、错误映射、`flush`/线程安全）。
- 内含边界红线：敏感字段由调用方在写入前避免、不把 `EGLC` 当 `app_id`、导出路径由宿主指定、外部只读不调 `Core::open`、不内置 MCP。

## 安装与使用

**方式一：安装为 Agent 的 user skill**

把 `eglc/` 目录（内含 `SKILL.md`）放到所用客户端的用户技能目录，例如：

```bash
cp -r skill/eglc ~/.doubao/agent_mode/workspace/.user_skills/eglc
# 或按当前客户端实际的 skill_root 放置
```

**方式二：让 AI 直接读取**

在对话中让 AI 先读取本仓库的 `skill/eglc/SKILL.md`，再按其中流程执行。

安装后无需手动运行脚本；当任务命中触发词时由 AI 自动加载并按流程操作。

## 触发词

EGLC、接入 EGLC、用 EGLC 写日志、EGLC SDK、eglc 依赖、EGLC 查询导出、EGLC 日志、给项目接日志、升级 EGLC、同步 EGLC skill。

**不适用**：非 EGLC 日志库选型、通用日志概念问答、单纯给 EGLC 仓库发版打包（走 egr）。

## 版本与发布

- 当前版本：skill **0.19.0**（适配 SDK 0.17.0；skill 与 SDK 各自独立版本线）
- 发布：进入 GitHub Release（仓库内镜像 `releases/`）：<https://github.com/ElegantGeek/eglc/releases>
- 源码：<https://github.com/ElegantGeek/eglc>（skill 位于 `skill/`）

## 许可

MIT License，见仓库根 [LICENSE](../LICENSE)。

# EGLC · Elegant Geek Log Core

<p align="center"><img src="SDK/assets/brand/eglc-icon-192.png" width="112" alt="EGLC logo"></p>

**EGLC** 是面向 Rust 宿主的日志与审计能力套件，同一个仓库交付两个产物：

| 产物 | 位置 | 作用 |
|---|---|---|
| **skill** | [`skill/`](skill/README.md) | AI 工作模式下的 EGLC 接入与维护技能：先读它，再按流程接 SDK 或改 SDK |
| **SDK** | [`SDK/`](SDK/README.md) | 可嵌入 Rust 宿主的日志库 `eglc`：审计事件 + 诊断日志、分段存储、查询、统计与 JSONL 导出 |

两者共用同一版本线，当前统一版本为 **0.16.0**。

## 从哪里开始

- **要把 EGLC 接进宿主项目，或用 AI 维护 EGLC**：先读 [skill/README.md](skill/README.md)，技能入口是 [skill/eglc/SKILL.md](skill/eglc/SKILL.md)。
- **直接看 SDK 的接口、配置、示例与文档**：读 [SDK/README.md](SDK/README.md)。

## 仓库结构

```text
.
├── README.md              # 仓库首页（本文件）
├── LICENSE                # MIT
├── Cargo.toml             # Cargo workspace（成员：SDK）
├── SDK/                   # Rust SDK 产物
│   ├── README.md          # SDK 详细说明
│   ├── Cargo.toml         # crate: eglc
│   ├── src/ tests/ examples/ docs/ schema/ meta/ scripts/ assets/
│   └── LICENSE
├── skill/                 # 技能产物
│   ├── README.md
│   └── eglc/SKILL.md
└── releases/              # 仓库内发布产物副本（0.16.0 起）
```

## 快速验证 SDK

在仓库根执行：

```bash
cargo test                  # 通过根 workspace 测试 SDK
bash SDK/scripts/ci.sh      # 完整门禁：fmt、clippy、默认/全特性测试、示例、doc
```

宿主接入方式（路径依赖或 git 依赖）见 [SDK/README.md](SDK/README.md) 的「安装」段。

## 版本与发布

- 当前版本：`0.16.0`（SDK 与 skill 统一版本号）
- SDK 与 skill 同一版本随同一个 GitHub Release 发布：<https://github.com/ElegantGeek/eglc/releases>
- 仓库内同步查看与下载：[releases/0.16.0/](releases/0.16.0/)（入口见 [releases/README.md](releases/README.md)）

## 许可

MIT License，见 [LICENSE](LICENSE)。作者 Elegant Geek（elegantgeek.cn）。
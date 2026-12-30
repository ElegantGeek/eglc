# eglc-dev 1.0.2

EGLC 仓库的确定性维护 CLI（Python 3.11+ 标准库，无第三方依赖）。

## 命令

```bash
eglc-dev info                 # 当前 SDK / skill / CLI / releases 状态
eglc-dev check                # 版本、文档、锁文件、四组件、技能副本、egs-lint
eglc-dev check --ci           # 追加运行 bash SDK/scripts/ci.sh 全套门禁
eglc-dev sync-skill           # 同步仓库 SKILL.md 到本地用户技能副本
eglc-dev sync-skill --check   # 只检查不写入
```

退出码：`0` 成功；`1` 检查失败或副本不一致；`2` 用法/仓库路径错误。

## 安装

```bash
ln -sf /path/to/eglc/tools/eglc-dev/eglc-dev ~/.local/bin/eglc-dev
```

不传 `--repo` 时自动按脚本位置定位仓库；也可用环境变量 `EGLC_REPO`、`EGLC_SKILL_COPIES`、`EGLC_DEV_DOC` 覆盖。

# Codexdeep 维护工作流

## 仓库拓扑（三个 remote）

```text
BigPizzaV3/CodexPlusPlus          upstream（只读来源）
      ▲ ③ PR（从 fork 分支发起）
      │
ZhaowTao/Codexplusplusplus        fork（PR 发射器，只放 PR 分支）
      ▲ ② 推功能/PR 分支
      │
ZhaowTao/codexdeep                origin（唯一主开发库）
      ▲ ① fetch + merge
      │
  本地 clone（origin / upstream / fork）
```

本地 remote 配置：

```bash
git remote add origin  ssh://git@ssh.github.com:443/ZhaowTao/codexdeep.git
git remote add upstream ssh://git@ssh.github.com:443/BigPizzaV3/CodexPlusPlus.git
git remote add fork   ssh://git@ssh.github.com:443/ZhaowTao/Codexplusplusplus.git
```

## 纪律（违反会出事）

- `main` 只属于 codexdeep；**绝不把 main 推到 fork**。
- fork 上只存在"要提给上游的 PR 分支"。
- PR 分支必须基于最新 `upstream/main` 创建，只包含该功能的提交，**不得混入品牌化改动**（改名、删赞助、新图标、更新源等）。
- 本地那个被品牌化污染的 `codex/deepseek-official-onboarding` 分支不要再操作（PR #1798 的头在 fork 上仍是干净的 be34715）。

## 同步上游（每周 / 每次上游发版后）

```bash
git checkout main
git fetch upstream
git merge upstream/main        # 品牌文件冲突手动保留自己的版本
git push origin main
```

冲突处理：品牌文件（README、tauri.conf.json、update.rs、安装脚本、i18n）冲突时保留自己的版本：

```bash
git checkout --ours <品牌文件>  # 冲突时取当前 main 版本
git add <品牌文件>
```

代码文件冲突要逐个看：上游的修复优先，品牌冲突才保留自己的。

## 新功能双线落地（功能先进自己的版本）

```bash
# 1. 产品功能分支：开发、测试、合并进 main
git checkout -b feat/xxx main
# ... 开发 ...
git add -A && git commit
git checkout main && git merge feat/xxx && git push origin main

# 2. 想要贡献给上游时，挑出干净的功能提交
git fetch upstream
git checkout -b pr/xxx upstream/main
git cherry-pick -x <功能 commit hash>
git push fork pr/xxx
# 在 GitHub 上从 fork 的 pr/xxx 分支发起 PR
```

PR 结果不影响产品：被接受 → 之后 merge 上游时功能回流；被拒绝/搁置 → 功能已在 main 上，不受影响。

## PR #1798 保护（DeepSeek 官方接入）

- 干净工作分支已建好：`pr/deepseek-clean`（基于 fork 上干净的 be34715）。
- 上游要求修改时，**只在 `pr/deepseek-clean` 上改**，然后安全推送：

```bash
git push fork pr/deepseek-clean:codex/deepseek-official-onboarding --force-with-lease
```

- 不要 `git push fork codex/deepseek-official-onboarding`（那是本地被品牌化污染的分支）。

## 常用命令速查

```bash
git fetch upstream main                 # 拉上游最新
git fetch fork                          # 拉 fork 最新（PR 分支）
gh pr list --repo BigPizzaV3/CodexPlusPlus --author ZhaowTao   # 查看我的 PR
gh pr view 1798 --repo BigPizzaV3/CodexPlusPlus               # 查看 DeepSeek PR
```

## 状态记录

- 2026-08-09：配好三个 remote；`pr/deepseek-clean` 保护分支已建立；upstream/main 已到 v1.2.45（chore: prepare v1.2.45），尚未合入 main。

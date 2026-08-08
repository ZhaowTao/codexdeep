# Codexdeep 仓库工作规范

本仓库是独立的 Codexdeep 项目（AGPL-3.0），基于 Codex++（BigPizzaV3/CodexPlusPlus）修改而来。在此仓库工作的 agent 需遵守以下约定：

## 基本原则

- 保留 `LICENSE`（AGPL-3.0）与 `THIRD_PARTY_NOTICES.md` 不动。
- README 版权区保留原作者版权行（`Copyright (C) 2026 BigPizzaV3`），新增修改版权行。
- 不引入上游赞助商、广告或收款渠道内容。

## 兼容性约束

- crate/二进制名 `codex-plus-core`、`codex-plus-launcher`、`codex-plus-manager` 不随意改动。
- `codexplusplus://` 协议 scheme、`LEGACY_RELAY_PROVIDERS`、供应商配置名 `CodexPlusPlus` 为兼容旧配置的保留项，不要修改。
- 修改 i18n 文案后必须运行 `node tools/i18n-verify.mjs`。

## 常用命令

```bash
cd apps/codex-plus-manager
npm run check
npm run vite:build
cd ../..
cargo fmt --all -- --check
cargo test
```

## 分支与提交

- 提交信息遵循 conventional commits（`feat:` / `fix:` / `chore:` / `docs:` 等）。
- 改动前先跑相关测试，保持测试全绿。

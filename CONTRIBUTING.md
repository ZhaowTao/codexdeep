# Contributing to Codexdeep

Thanks for your interest in contributing to Codexdeep!

Codexdeep is an AGPL-3.0 project forked from [Codex++](https://github.com/BigPizzaV3/CodexPlusPlus). Before contributing, please:

1. Read the [README](README.md) and the license.
2. Open an issue or discuss your change first for non-trivial work.
3. Keep changes scoped and covered by tests.

## Getting started

```bash
git clone https://github.com/ZhaowTao/codexdeep.git
cd codexdeep
```

Frontend (Tauri manager):

```bash
cd apps/codex-plus-manager
npm ci
npm run check
npm run vite:build
```

Rust workspace:

```bash
cargo fmt --all -- --check
cargo test
cargo build --release
```

## Pull request checklist

- Tests pass (`cargo test`, `npm run check`).
- `node tools/i18n-verify.mjs` passes after i18n changes.
- No stale references to upstream branding, sponsors, or ad sources.
- AGPL notices and the original copyright line stay intact.

## License

By contributing, you agree that your contributions are licensed under the same AGPL-3.0 license as the project.

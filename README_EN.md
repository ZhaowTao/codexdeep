# Codexdeep

<p align="center">
  <img src="docs/images/codexdeep.png" alt="Codexdeep icon" width="160">
</p>

<p align="center">
  <a href="README.md">中文</a> | English
</p>

<p align="center">
  <img alt="Release" src="https://img.shields.io/github/v/release/ZhaowTao/codexdeep">
  <img alt="Stars" src="https://img.shields.io/github/stars/ZhaowTao/codexdeep">
  <img alt="License" src="https://img.shields.io/github/license/ZhaowTao/codexdeep">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.85%2B-orange">
  <img alt="Tauri" src="https://img.shields.io/badge/tauri-2.x-24C8DB">
</p>

> This project is a modified version of [Codex++](https://github.com/BigPizzaV3/CodexPlusPlus) (by BigPizzaV3, AGPL-3.0), modified in 2026-08. Thanks to the original author for the open-source work.

Codexdeep is an external launcher and manager for the OpenAI Codex / ChatGPT desktop app. It uses the Chromium DevTools Protocol and a local helper for provider switching, protocol conversion, session management, and UI enhancements without modifying the official app's `app.asar` or writing patches into the installation directory.

## Highlights

- **Official DeepSeek integration**: a three-step wizard (pick model → enter key → preview config) that talks to DeepSeek over the native Responses protocol, with no protocol translation layer in between.
- Provider management: official login, official login + API, pure API, and aggregate providers with failover / conversation round-robin / request round-robin / weighted round-robin.
- Model & context: per-model context windows (`1M`, `200K`, or plain numbers) with automatic `model_catalog_json` generation so Codex uses the right window per model.
- VLM image analysis, session management, UI enhancements, script & theme marketplaces, update and diagnostics.

## Download

Get the latest installer from [GitHub Releases](https://github.com/ZhaowTao/codexdeep/releases):

- Windows: `Codexdeep-*-windows-x64-setup.exe`
- macOS Intel: `Codexdeep-*-macos-x64.dmg`
- macOS Apple Silicon: `Codexdeep-*-macos-arm64.dmg`

Two entry points are installed:

- `Codexdeep`: silently starts the official desktop app with saved provider settings and enhancements.
- `Codexdeep Manager`: manages providers, models, tools, plugins, sessions, enhancements, scripts, updates, and diagnostics.

For first-time setup, open the manager, verify the detected app path, configure a provider and optional enhancements, then launch through `Codexdeep`. The Windows installer creates desktop and Start Menu shortcuts. The macOS DMG installs `/Applications/Codexdeep.app` and `/Applications/Codexdeep 管理工具.app`.

## Features

| Module | Features |
| --- | --- |
| DeepSeek onboarding | Three-step wizard, official model metadata templates (reasoning tiers, tool formats), native Responses direct connect, config sections compatible with the official script |
| Providers | Official login, official login + API, pure API, aggregate providers; Responses / Chat Completions; model test, model list, Provider Doctor, cc-switch and link import |
| Models & context | Per-model context windows, auto-compact threshold, `model_catalog_json`, common config, per-provider MCP / Skill / Plugin selection |
| Sessions | Local session scanning, batch delete, Markdown export, token usage history, provider metadata sync and backups |
| Codex enhancements | Plugin marketplace & model whitelist, session actions, paste fix, Chinese UI, fast launch, session width & scroll restore, service tier controls, Goals, Stepwise, image overlay |
| Workflows | Project move, upstream worktree, thread ID, Zed Remote project detection and opening |
| Scripts & maintenance | User script install/toggle, app detection, shortcuts, watcher, environment conflict checks, diagnostics, health checks, Release updates |

Every UI enhancement can be disabled independently. With the master enhancement switch off, Codexdeep still works as a provider and launch manager.

## Provider modes

| Mode | Use | Auth boundary |
| --- | --- | --- |
| Official login | ChatGPT / Codex official account only | Clears custom providers and API keys, keeps official login |
| Official login + API | Keeps the official account and plugin entry, model requests go through a compatible API | API key written to provider bearer token, not to pure-API `auth.json` |
| Pure API | No official account; fully custom Base URL / Key | Isolated `config.toml` and API key, no official auth mixing |
| Aggregate | Routes among multiple API providers | Failover, conversation round-robin, request round-robin, weighted round-robin |

Each provider supports Responses or Chat Completions protocol, model list, test model, User-Agent, context window, auto-compact threshold, and enabled MCP servers / skills / plugins. Chat Completions can be converted to the Responses protocol through a local proxy.

Provider switches save the current config first, then write the target config. Real API keys stay on your machine only; do not put them into logs, screenshots, or issues.

## Codex UI enhancements

- Session delete, batch delete, Markdown export, and project move.
- Plugin marketplace unlock, plugin auto-expand, and model whitelist handling.
- Rich-text paste to plain text, forced Chinese UI, faster startup, native menu localization.
- Session width, scroll position restore, thread ID, service-tier switching, Goals.
- Stepwise next-step suggestions with per-provider API/model/count/timeout settings.
- Upstream worktree, Zed Remote, custom image overlay, and user scripts.

Settings that depend on renderer injection generally require saving and restarting Codexdeep.

## Updates and installers

Codexdeep publishes installers through GitHub Releases. Windows builds an NSIS installer; macOS builds Intel x64 and Apple Silicon arm64 DMGs.

The manager's About page can check for and launch updates. The silent launcher opens the manager with an update prompt when a new version is found.

## Data locations

- Codex config: `~/.codex/config.toml`
- Codex login: `~/.codex/auth.json`
- Codex local database: `~/.codex/sqlite/*.db` when available, legacy fallback `~/.codex/state_5.sqlite`
- Codexdeep state and logs: `~/.codex-session-delete/`
- Provider sync backups: `~/.codex/backups_state/provider-sync`

## FAQ

### The Codexdeep menu does not appear

Launch through the `Codexdeep` entry instead of opening the official app directly. Check the detected app path, launch status, and diagnostic logs in the manager's Maintenance and About pages.

### Requests fail after switching providers

Run the model test or Provider Doctor for the provider and confirm protocol, Base URL, key, and test model. Pure API and official-mixed modes use different auth locations; do not copy `auth.json` between modes.

### What is the difference between upstream worktree and the native Codex flow?

Codexdeep's upstream worktree is equivalent to updating the remote branch first, then:

```bash
git worktree add -b <new-branch> <worktree-path> upstream/<base-branch>
```

The new worktree starts from the fresh remote tracking branch instead of the local HEAD used by the current session. If Codexdeep cannot safely recognize the current Codex version's native worktree form, use the Codexdeep menu and fill in repository path, branch name, worktree path, remote, and base branch manually.

### macOS says the app is damaged or cannot be opened

Unsigned/unnotarized installers may be blocked by Gatekeeper. If this happens, run:

```bash
sudo xattr -rd com.apple.quarantine /Applications/Codexdeep\ 管理工具.app
sudo xattr -rd com.apple.quarantine /Applications/Codexdeep.app
```

Then reopen `Codexdeep` or `Codexdeep Manager`.

### Does macOS Intel work?

Yes. Releases ship `macos-x64.dmg` and `macos-arm64.dmg`; Intel Macs should use the x64 package.

## Development

```bash
# Frontend checks
cd apps/codex-plus-manager
npm ci
npm run check
npm run vite:build

# Rust checks
cd ../..
cargo fmt --all -- --check
cargo test
cargo build --release
```

Main structure:

```text
apps/
  codex-plus-launcher/          silent launcher entry
  codex-plus-manager/           Tauri manager
assets/inject/
  renderer-inject.js            enhancement script injected into the Codex renderer
crates/
  codex-plus-core/              launch, injection, config, update, install, bridge
  codex-plus-data/              session data, export, provider sync
scripts/installer/
  windows/Codexdeep.nsi         Windows NSIS installer
  macos/package-dmg.sh          macOS DMG packaging
```

## License

Copyright (C) 2026 BigPizzaV3 (original Codex++ author)
Copyright (C) 2026 ZhaowTao (Codexdeep modifications)

This project is licensed under the [GNU Affero General Public License v3.0](LICENSE), SPDX identifier `AGPL-3.0-only`. Modified versions that are distributed or offered to users over a network must provide the corresponding source code as required by AGPLv3.

The license covers this project's own code only. It does not grant rights to OpenAI, ChatGPT, Codex trademarks, application assets, or other third-party content.

## Compatibility

Codexdeep depends on the official desktop app's page structure, CDP behavior, and local data formats. Official app updates may require injection updates. Keep backups before changing provider configuration or local session data.

# lapis-launcher

Pure-Rust native desktop game launcher built on `gpui-kit` + `gpui-component` and `lapis-core` (zero Node/WebView/Tauri). Sync scope is **local + server/cloud remotes only** (no P2P).

## Rules
- **Scope:** Read only files relevant to the task.
- **Size:** Keep every Rust source file under ~300 lines, one clear responsibility per file.
- **Safety:** Zero `.unwrap()` or `.expect()` in production Rust code (allowed only inside `#[cfg(test)]` tests); workspace Clippy denies both.
- **UI & Tokens:** Use `gpui_kit::component::*` (`ActiveTheme`, `button`, `dialog`, `input`, `sidebar`, `table`, etc.) and `theme.rs` tokens—avoid hardcoded ad-hoc colors in views.
- **Brand Logo:** Use only the backgroundless crystal gem logo (`icons/lapis-gem.svg` / `assets/brand/lapis-gem.svg`). Never reintroduce any square/blue-background logo asset.
- **Verify:** Run `just verify` before finishing (`cargo fmt --check`, clippy, workspace tests, `xtask docs-check`).
- **Commits:** Never run `git commit` or `git push` unless explicitly asked; no `Co-Authored-By` trailers. Keep `CLAUDE.md` under 60 lines.

## Workspace Map
| Area | Path |
| :--- | :--- |
| Core engine facade, live & mock backends, DTOs | `crates/lapis-launcher-core/src/` |
| Backend operation dispatch (`pub async fn`) | `crates/lapis-launcher-core/src/backend/dispatch.rs` |
| Native GPUI app, state, theme, assets | `crates/lapis-launcher-app/src/` |
| Views (shell, library, detail, search, settings, tools) | `crates/lapis-launcher-app/src/views/` |
| Bundled icon & brand SVG/PNG assets | `crates/lapis-launcher-app/assets/`, `icons/` |
| Workspace CLI (`fetch-extensions`, `docs-check`) | `xtask/src/` |
| Pinned official extensions manifest | `bundled-extensions.json` |
| Developer recipes | `justfile` |

## Commands
- `just dev` — run `cargo run -p lapis-launcher` against live `lapis-core`
- `just dev-mock` — run with `--mock` fixture library (`--mock-empty` via `just dev-mock-empty`)
- `just fetch-extensions` — download & verify pinned zips into `resources/extensions/` (`--dry-run` for offline check)
- `just docs-check` — verify `dispatch.rs`, `bundled-extensions.json`, safety rules, and logo compliance
- `just verify` — format check, clippy (`-D warnings`), workspace tests, and `docs-check`
- `just build-release` — release build (`cargo build --release -p lapis-launcher`)

## Terminology
- **Filesystem overlay (`lapis-fs`)**: `.lapis-vanilla/` layering mechanism for emulators, patches, and mods.
- **Storefront emulators (`lapis-emu-*`)**: emulator extensions applied via filesystem overlay.
- **In-game HUD (`lapis-hud`)**: overlay communicating over local Lapis IPC.

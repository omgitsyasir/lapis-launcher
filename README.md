<div align="center">

<img src="icons/lapis-gem.svg" width="96" alt="Lapis Launcher" />

# Lapis Launcher

**Pure-Rust native desktop game launcher — zero WebView, zero Node, zero Tauri.**

**Branch:** `lapis-launcher-gpui` · **Version:** `0.1.8-pre.11` · **License:** [MPL-2.0](LICENSE) · **Platforms:** Windows & Linux

[Highlights](#highlights) · [What It Does](#what-it-does) · [Development & Disk-Safe Commands](#development--disk-safe-commands) · [Data Isolation](#data-isolation) · [Workspace Layout](#workspace-layout) · [Related Projects](#related-projects)

</div>

> [!NOTE]
> `lapis-launcher-gpui` is the native **GPUI + `gpui-component`** edition of Lapis Launcher.
> From `0.1.8-pre.11` the **Windows** releases ship the launcher in [`rune-trial/`](rune-trial/README.md),
> drawn with [Rune](https://github.com/anomalyco/rune). It uses the same library, settings and extensions.
> Linux releases still ship the GPUI launcher described below.
> Sync is scoped strictly to **Local + Server/Cloud remotes only (no P2P)**. Keep your own backup copy of any save files you care about.

---

## Highlights

- **100% Pure Rust Native UI** — Rendered directly on the GPU with **GPUI + `gpui-component`** (`gpui-kit`), backed by `lapis-core`. No WebView2, no Electron, no Node.js, and no Tauri runtime.
- **Local + Server/Cloud Sync Only (No P2P)** — Sync saves, achievements, and playtime across your machines using Local/NAS folders, WebDAV, S3-compatible storage, or Google Drive—with client-side encryption and conflict resolution, and zero peer-to-peer networking.
- **Themes & Per-Game Hero Accents** — Ships with a **Pure Black OLED** (`Lapis OLED`) default alongside `Lapis Navy`, `Tokyo Night`, `Catppuccin Mocha`, and `Lapis Light`, **12 curated accent colors**, and dynamic **per-game hero accents** extracted from game artwork.
- **Custom Desktop Shell** — Frameless custom titlebar, interactive UI scaling (`Ctrl +` / `Ctrl -` / `Ctrl 0`), a **`Ctrl+K` Command Palette** for instant navigation and actions, and a custom gaming SVG icon set.
- **Beta-Aware Updates** — Built-in update checks that respect beta/prerelease channels cleanly.
- **Reliable Integrations** — Fixed Google Drive OAuth external browser opener and fixed Discord Rich Presence local pipe detection with standard `SET_ACTIVITY` RPC fallback.

---

## What It Does

<table>
<tr>
<td width="50%" valign="top"><b>Manage Local &amp; Catalog Libraries</b><br>Point Lapis at an installed game folder and probe executables automatically, or browse and link entries from Steam metadata with descriptions, artwork, and achievement schemas.</td>
<td width="50%" valign="top"><b>Server &amp; Cloud Save Sync</b><br>Carry saves, achievements, and playtime across PCs over your own Local/NAS folder, WebDAV, S3-compatible server, or Google Drive remote with local passphrase encryption.</td>
</tr>
<tr>
<td valign="top"><b>Save Snapshots &amp; History</b><br>Maintain versioned local snapshots of game saves and restore any earlier point-in-time backup in one click.</td>
<td valign="top"><b>Discord Rich Presence</b><br>Show what you are playing in Discord with live previews, privacy levels, per-game presence overrides, and resilient pipe/RPC reconnects.</td>
</tr>
<tr>
<td valign="top"><b>Steam Emulator &amp; In-Game HUD</b><br>Apply bundled overlay packs (<code>lapis-emu-steam</code>) per launch with kernel anti-cheat / invasive DRM guards, and receive achievement toasts via <code>lapis-hud</code> over local IPC.</td>
<td valign="top"><b>Command Palette &amp; Shortcuts</b><br>Press <code>Ctrl+K</code> anywhere to jump between views, filter games, or switch themes; adjust UI density live with <code>Ctrl +</code>, <code>Ctrl -</code>, and <code>Ctrl 0</code>.</td>
</tr>
</table>

---

## Development & Disk-Safe Commands

### Prerequisites

- **Rust toolchain:** `1.90+` (Edition 2024)
- **Windows:** Microsoft C++ Build Tools (MSVC) + PowerShell 7 (`pwsh`)
- **Linux:** Vulkan / Wayland / X11 development headers required by GPUI
- **Task runner:** [`just`](https://github.com/casey/just)

### Disk-Safe Dev Recipes

Development builds can clone your live data into an ephemeral temp folder (skipping heavy `media` and `cache` directories) and automatically sweep stale temp folders so your real profile and disk space stay clean:

| Command | Behavior |
| :--- | :--- |
| `just dev` | Interactive mode prompt (defaults to cloning live data into an auto-deleted temp dir) |
| `just dev-clone` | Clone live release DB & config into an ephemeral temp dir (auto-deleted on close) |
| `just dev-temp` | Launch with a blank ephemeral temp dir (auto-deleted on close) |
| `just dev-mock` | Launch with rich in-memory mock library fixtures (zero disk writes) |
| `just dev-mock-empty` | Launch with empty in-memory mock fixtures |
| `just dev-live` | Launch directly against your live release data directory |
| `just clean-bloat` | Sweep `target/debug/incremental` and orphaned `lapis-gpui-dev-*` temp dirs |
| `just fetch-extensions` | Download and verify pinned official extensions into `resources/extensions/` |
| `just build-release` | Build optimized release binary with `CARGO_INCREMENTAL=0` to prevent disk bloat |
| `just verify` | Run `cargo fmt --check`, `clippy -D warnings`, `cargo test --workspace`, and `xtask docs-check` |

> [!TIP]
> Running Cargo directly is also supported (`cargo run -p lapis-launcher -- --mock`, `--mock-empty`, or `cargo build --release -p lapis-launcher`), and `just docs-check` validates dispatch parity, bundled extension pins, zero-`unwrap`/`expect` safety, and brand logo rules.

---

## Data Isolation

The GPUI branch uses its own dedicated application data directory so it never collides with legacy builds:

| Platform | Default Data Directory |
| :--- | :--- |
| **Windows** | `%LOCALAPPDATA%\dev.lapis.launcher-gpui` |
| **Linux** | `$XDG_DATA_HOME/dev.lapis.launcher-gpui` *(falls back to `~/.local/share/dev.lapis.launcher-gpui`)* |

Set `LAPIS_DATA_DIR` to override the active data path at any time (handled automatically by `just dev-clone` and `just dev-temp`).

---

## Workspace Layout

```mermaid
flowchart LR
    app["lapis-launcher (GPUI app)"] --> core["lapis-launcher-core (Live / Mock facade)"]
    core --> engine["lapis-core (P2P-free engine)"]
    engine --> games["Local game folders & saves"]
    engine <-->|local IPC| run["Running game: HUD & emulator"]
    engine --> ext["Extensions"]
    ext --> remote["Local / NAS / WebDAV / S3 / Google Drive"]
```

| Crate / Path | Role |
| :--- | :--- |
| `crates/lapis-launcher-core` | Backend facade (`LiveBackend` / `MockBackend`), DTOs, and async dispatch |
| `crates/lapis-launcher-app` | Native GPUI desktop app (`gpui-kit` + `gpui-component`), themes, shell, views |
| `xtask` | Workspace CLI (`fetch-extensions`, `docs-check`) |
| `scripts/dev.ps1` | Disk-safe dev runner with ephemeral temp cloning & cleanup |
| `bundled-extensions.json` | Pinned official extension releases |

---

## Related Projects

| Project | Role |
| :--- | :--- |
| [lapis-core](https://github.com/omgitsyasir/lapis-core) (`lapis-core-gpui`) | P2P-free headless Rust engine powering `lapis-launcher-gpui` (`0.1.0-gpui.1`) |
| [lapis-extensions-official](https://github.com/omgitsyasir/lapis-extensions-official) (`lapis-ext-gpui`) | Official sidecars: `lapis-meta-steam`, `lapis-discord`, and `lapis-remote-store` |
| [lapis-hud](https://github.com/omgitsyasir/lapis-hud) | In-game overlay for achievement toasts and quick menu |
| [lapis-emu](https://github.com/omgitsyasir/lapis-emu) | Steam API emulator extension |

---

## Documentation & License

- [Privacy](PRIVACY.md)
- [Bundled extensions](docs/reference/bundled-extensions.md)
- [Report a problem](https://github.com/omgitsyasir/lapis-launcher/issues)

Lapis Launcher is open source under the [Mozilla Public License 2.0](LICENSE).

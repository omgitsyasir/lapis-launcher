<div align="center">

# Lapis Launcher

**A local-first launcher for the games already on your PC, with your saves on storage you control.**

[![Beta v0.4.0-beta.1](docs/assets/readme/badge-release.svg)](https://github.com/omgitsyasir/lapis-launcher/releases/tag/v0.4.0-beta.1)
![Windows and Linux](docs/assets/readme/badge-platforms.svg)
[![License MPL-2.0](docs/assets/readme/badge-license.svg)](LICENSE)
[![verify](https://github.com/omgitsyasir/lapis-launcher/actions/workflows/verify.yml/badge.svg?branch=dev)](https://github.com/omgitsyasir/lapis-launcher/actions/workflows/verify.yml)

[Download the beta](https://github.com/omgitsyasir/lapis-launcher/releases/tag/v0.4.0-beta.1) · [What it does](#what-it-does) · [Privacy](PRIVACY.md) · [Build from source](#build-from-source)

<img src="docs/assets/readme/library.webp" alt="The Lapis library: a grid of games with their install state and playtime" width="900">

</div>

> [!NOTE]
> Lapis is in beta. Launching games, save sync and peer-to-peer transfers have not been tested
> end to end for this release, so keep your own copy of any save you care about.

## What it does

<table>
<tr>
<td width="50%" valign="top"><b>Add your games</b><br>Point Lapis at an installed folder (a repack, a local copy) and let it probe it, or fill in the details yourself.</td>
<td width="50%" valign="top"><b>Search and add from Steam</b><br>Browse the Steam catalogue, add a game to your library from it, or link one you have to its entry for descriptions and artwork.</td>
</tr>
<tr>
<td valign="top"><b>Steam emulator</b><br>For games you own: swap one onto the bundled <code>lapis-emu</code> while it runs. Games where Lapis detects invasive DRM or kernel anti-cheat are refused; other known protection asks you first.</td>
<td valign="top"><b>Save snapshots</b><br>Keep a history of a game's saves and restore an older one.</td>
</tr>
<tr>
<td valign="top"><b>Multi-device sync</b><br>Carry saves, achievements and playtime between your own PCs, and choose what to keep when saves conflict.</td>
<td valign="top"><b>Your own remote</b><br>Google Drive, S3-compatible storage, WebDAV, or a folder or NAS. That includes an S3 or WebDAV server you host.</td>
</tr>
<tr>
<td valign="top"><b>Send games to friends</b><br>Pair with a friend by code or invite link, then send them an installed game. They decide whether to take it.</td>
<td valign="top"><b>Discord Rich Presence</b><br>Show what you are playing, with a preview and per-game overrides. On by default, easy to turn off.</td>
</tr>
<tr>
<td valign="top"><b>In-game HUD</b><br>Achievement toasts and a basic quick menu (session time and recent unlocks) in an overlay window. It does not show over exclusive fullscreen. On Linux it is X11 only (XWayland on Wayland desktops).</td>
<td valign="top"><b>Playtime stats</b><br>See how much you have played, when, and on which device.</td>
</tr>
</table>

<table>
<tr>
<td width="33%" valign="top"><img src="docs/assets/readme/game-page.webp" alt="A game page with Play, sync status and an overview"><br><sub><b>Game page</b></sub></td>
<td width="33%" valign="top"><img src="docs/assets/readme/devices-sync.webp" alt="Devices and sync settings with a linked device and a cloud remote"><br><sub><b>Devices and sync</b></sub></td>
<td width="33%" valign="top"><img src="docs/assets/readme/connection.webp" alt="Connection settings showing reachability and STUN servers"><br><sub><b>Connection settings</b></sub></td>
</tr>
</table>

<div align="center"><sub>Screenshots show sample data with made-up games.</sub></div>

## What sets it apart

- **Local-first and private.** No telemetry, analytics or crash reporting, no Lapis account, and no
  server run by the Lapis developers. Some features contact other services (Steam, GitHub, STUN
  servers, Discord); [PRIVACY.md](PRIVACY.md) lists each one.
- **Your storage, your keys.** Cloud and folder remotes are yours. Data is encrypted on your PC with
  your passphrase before upload, unless you turn encryption off.
- **Peer-to-peer, not a cloud store.** Lapis does not sell or host games. Transfers go from one
  paired PC to another, directly where possible, or through a relay you set up.
- **Open extension system.** Add extensions from GitHub, a file or a folder. One you add stays off
  until you turn it on, after a list of what it asks for. "Official" only means it ships in the
  installer; those start on and can be turned off. Permissions are not a sandbox: an enabled
  extension runs with your user rights.
- **Built on [lapis-core](https://github.com/omgitsyasir/lapis-core).** The engine is a separate,
  UI-agnostic Rust library.

## Coming next

Planned, and **not in the current beta**. The beta already has a simple friend list (pair by code or
invite link, then send games and extensions); these build on it:

- Friend requests and friend profiles
- Presence: see what friends are playing
- Stat comparison with friends
- Co-op connections between friends over the internet

## Install

Get **[v0.4.0-beta.1](https://github.com/omgitsyasir/lapis-launcher/releases/tag/v0.4.0-beta.1)**.
It is a beta that you install by hand; the built-in updater does not offer beta builds.

| Platform | File | Good to know |
| :--- | :--- | :--- |
| Windows (x64) | `x64-setup.exe` | Not code-signed: if SmartScreen warns, choose **More info**, then **Run anyway**. Installs per user. |
| Linux (x86_64) | `.AppImage` or `.deb` | The `.deb` never updates itself. |

OneDrive and Dropbox sign-in are not available in this build. See the release notes for the other
known limits.

## Build from source

<details>
<summary>Prerequisites and commands</summary>

You need:

- Node.js 24 and pnpm (the version is pinned in [package.json](package.json))
- A stable Rust toolchain
- The Tauri 2 system requirements: Microsoft C++ Build Tools and WebView2 on Windows; on Linux, the
  packages listed in [the CI workflow](.github/workflows/verify.yml)
- Optional, for the recipes in the [justfile](justfile): `just` and PowerShell 7

```sh
git clone https://github.com/omgitsyasir/lapis-launcher
cd lapis-launcher
pnpm install
node scripts/release/fetch-extensions.ts   # the bundled official extensions
pnpm tauri dev                             # run the app
```

`pnpm dev` runs only the interface, with sample data, at `http://localhost:1420`. `just bundle`
builds installers.

A development build uses the same data folder as an installed copy. Set `LAPIS_DATA_DIR` to an empty
folder to keep them apart. Cloud sign-in and Discord Rich Presence need app IDs that a source build
does not include.

</details>

## Documentation

- [Privacy](PRIVACY.md)
- [Launcher reference](docs/reference/README.md): commands, events and the data adapter
- [Bundled extensions](docs/reference/bundled-extensions.md)
- [Writing extensions](https://github.com/omgitsyasir/lapis-core/blob/v0.1.0-beta.10/docs/extensions.md)
- [Report a problem](https://github.com/omgitsyasir/lapis-launcher/issues) (issues are public)

## How it fits together

```mermaid
flowchart LR
    app["Lapis Launcher"] --> core["lapis-core engine"]
    core --> games["Your game folders"]
    core <-->|local IPC| run["Running game: HUD and emulator"]
    core --> ext["Extensions"]
    ext --> remote["Your cloud, server or folder"]
    ext <--> peers["Your paired PCs"]
```

| Project | What it is |
| :--- | :--- |
| [lapis-core](https://github.com/omgitsyasir/lapis-core) | Headless Rust engine: library, installs, launching, save snapshots, extensions |
| [lapis-p2p](https://github.com/omgitsyasir/lapis-p2p) | Peer-to-peer networking engine and daemon that connects your devices directly |
| [lapis-extensions-official](https://github.com/omgitsyasir/lapis-extensions-official) | Steam metadata, Discord, peer-to-peer and cloud remote extensions |
| [lapis-hud](https://github.com/omgitsyasir/lapis-hud) | In-game overlay for achievement toasts and a quick menu |
| [lapis-emu](https://github.com/omgitsyasir/lapis-emu) | Steam API emulator extension |


## License

Lapis Launcher is open source under the [Mozilla Public License 2.0](LICENSE).

# Lapis Launcher, drawn with Rune

The launcher that Windows releases ship since 0.1.8-pre.11, drawn with
[Rune](https://github.com/anomalyco/rune). It replaces the GPUI app in `crates/lapis-launcher-app`,
which Linux releases still ship, and opens the same data folder, so either can go on where the other
left off. The folder keeps its first name, from when this was a trial.

```powershell
cd rune-trial
$env:LAPIS_TRIAL_MOCK = '1'   # an invented library; without it, your own is opened
cargo run
```

`just verify-rune` formats, lints and tests the launcher and its HUD.

## Where things are

| Path | What |
| :--- | :--- |
| `src/areas/<area>/` | A feature and its pages: library, edit, launch, sync, discord, get (adding, downloads, extensions), system (appearance, storage, updates) |
| `src/views/` | The window's frame, shared controls and the pages that show games |
| `src/logic/` | Rules without a window, most of them from the GPUI app |
| `src/engine.rs`, `src/live.rs` | The Lapis engine on threads of its own, and what the window does with its answers |
| `hud/` | The overlay shown while a game runs. Released beside the launcher as `lapis-rune-hud.exe` |

## Data

- The library, settings and extensions are in `%LOCALAPPDATA%\dev.lapis.launcher-gpui`, as before.
  `records.db` and `ui-prefs.json` are copied once before each new version first opens them; the last
  three copies are kept in `%LOCALAPPDATA%\dev.lapis.rune-trial\backup`, with this app's own choices and
  picture cache beside it.
- One program at a time can hold the library. A second one says so and only looks.
- Games install from Lapis servers; other Steam games are handed to the Steam client. The depot
  extension is never used to install or update, since it does not check who owns a game.
- Nothing here blocks the window: what reads files, the registry or the network goes through
  `State::ask` (the engine) or `State::aside` (a thread).

## Testing

- `--scene settings --size 1000x660 --snap out.png --settle` renders a page without a window, in debug
  builds; `--list-scenes` names them. `LAPIS_TRIAL_TAB=Discord` picks a tab, `LAPIS_TRIAL_GAME=3` a game,
  and `LAPIS_TRIAL_ENGINE=1` puts an engine behind the page, never on your own library.
- `LAPIS_DATA_DIR` points a debug build at another data folder, such as a copy.
- `LAPIS_TRIAL_COPIES=200` repeats the library for scrolling tests, and `LAPIS_TRIAL_INSTANCE=name` runs a
  second copy beside one already open.
- `scripts/test-update.ps1` runs before every release: it updates the last release on a clean machine
  and checks that no file of the player changed.

## Known issue

On at least one Radeon card (RX 7900 GRE, driver 32.0.32031.5009) a thread of AMD's Direct3D 12 driver
keeps one processor core busy from a few seconds after the start, also when minimised or in the tray. An
empty Rune window does it too, some of the time. Present modes, memory policies, frame latency and
releasing the device make no difference. Settings > System > Low-power drawing avoids it by drawing on
the processor.

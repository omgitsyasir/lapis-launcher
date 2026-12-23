# Rune trial

A standalone test of [Rune](https://github.com/anomalyco/rune) as the launcher UI, in the GPUI
app's style: Home, Library (banners or posters), game page and Ctrl+K. The GPUI app is unchanged.

```powershell
cd rune-trial
cargo run --release
```

- Rune is pinned by git revision in `Cargo.toml`; the toolchain is pinned to 1.99.1.
- If the installed launcher's data is present (`%LOCALAPPDATA%\dev.lapis.launcher-gpui`), its
  games, playtime and cached artwork are shown. Otherwise, or with
  `LAPIS_TRIAL_MOCK=1`, the mock library is used with generated artwork.
- F11 or the title-bar button toggles full screen; Esc leaves it.
- Closing the window keeps Lapis in the system tray. The tray menu reopens it, starts a recent
  game or quits.
- Trailers stream from the store (Rune cannot play HLS on Windows, so the trial feeds it the segments) and are never written to disk. Screenshots are cached under `%LOCALAPPDATA%\dev.lapis.rune-trial`. Metadata is read from the launcher's own database.
- Play and Stop run through the Lapis engine, on the same library as the installed launcher, so
  sessions, saves and overlays work the same. One of the two can hold the library at a time; while
  the other does, the trial only looks. The database is copied once, before the first opening, to
  `%LOCALAPPDATA%\dev.lapis.rune-trial\backup`.
- Install downloads from a Lapis server that has the game. Other Steam games are handed to the Steam
  client. The depot extension is not used here: it does not check who owns a game.
- Debug builds render headlessly: `--scene home|library|game --snap out.png --settle`.
- `LAPIS_TRIAL_COPIES=200` repeats the library for scrolling tests.
- The game page follows the Svelte launcher: logos sit where Steam pins them (read from
  `appcache/appinfo`, bottom-left without one) and the artwork glows behind the page.
- Pages: Home (the featured card turns every six seconds and waits under the pointer), Library,
  Discover (store tags and moods), Stats & Playtime, Extensions (with on and off switches) and Settings.
- A game's Overview shows patch notes, system requirements, save locations and DLC from the
  launcher's Steam cache.
- A game's Achievements tab lists what there is to earn and how rare each is (Lapis does not
  store which you have); Activity lists recent play sessions.
- `hud/` is an in-game overlay; build it once (`cargo build --release` there). It shows while a game runs, unless the
  Lapis HUD extension is on, which shows its own.
- Choices and favourites are saved to `%LOCALAPPDATA%\dev.lapis.rune-trial\prefs.json`.
- `LAPIS_TRIAL_INSTANCE=name` runs a second copy beside one already open.
- Known issue: on the AMD card this was built on, idle GPU rendering keeps one core busy (about
  100%, against about 8% with Settings > Low-power rendering).
- Not covered: gamepad input, a page for transfers, launch options, private play.

## Known issue

One CPU core can stay busy after some interactions, including reopening the window from the tray. On an AMD RX 7900 GRE the busy thread is inside the D3D12 driver while Rune draws no frames. `RUNE_CPU_FIRST=only` (CPU rendering) avoids it, with plainer effects.

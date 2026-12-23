# Rune trial

A standalone test of [Rune](https://github.com/anomalyco/rune) as the launcher UI, in the GPUI
app's style: Home, Library (banners or posters), game page and Ctrl+K. The GPUI app is unchanged.

```powershell
cd rune-trial
cargo run --release
```

- Rune is pinned by git revision in `Cargo.toml`; the toolchain is pinned to 1.99.1.
- If the installed launcher's data is present (`%LOCALAPPDATA%\dev.lapis.launcher-gpui`), its
  games, playtime and cached artwork are shown. It is opened read-only. Otherwise, or with
  `LAPIS_TRIAL_MOCK=1`, the mock library is used with generated artwork.
- F11 or the title-bar button toggles full screen; Esc leaves it.
- Closing the window keeps Lapis in the system tray. The tray menu reopens it, starts a recent
  game or quits.
- Trailers stream from the store (Rune cannot play HLS on Windows, so the trial feeds it the segments) and are never written to disk. Screenshots are cached under `%LOCALAPPDATA%\dev.lapis.rune-trial`. Metadata is read from the launcher's own database.
- Play and Install are simulated.
- Debug builds render headlessly: `--scene home|library|game --snap out.png --settle`.
- `LAPIS_TRIAL_COPIES=200` repeats the library for scrolling tests.
- The game page follows the Svelte launcher: logos sit where Steam pins them (read from
  `appcache/appinfo`, bottom-left without one) and the artwork glows behind the page.
- Not covered: gamepad input, settings, transfers, the live backend.

## Known issue

One CPU core can stay busy after some interactions, including reopening the window from the tray. On an AMD RX 7900 GRE the busy thread is inside the D3D12 driver while Rune draws no frames. `RUNE_CPU_FIRST=only` (CPU rendering) avoids it, with plainer effects.

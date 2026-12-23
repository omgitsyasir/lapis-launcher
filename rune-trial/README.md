# Rune trial

A standalone test of [Rune](https://github.com/anomalyco/rune) for the launcher UI: the library
grid and one game page on the mock backend. The GPUI app is unchanged.

```powershell
cd rune-trial
cargo run --release
$env:LAPIS_TRIAL_COPIES = 400; cargo run --release   # 2,000 cards
```

- Rune is pinned by git revision in `Cargo.toml`; the toolchain is pinned to 1.99.1.
- Debug builds render headlessly: `--scene library|detail --snap out.png --settle`.
- Artwork is generated; Play and Install do nothing.
- Not covered: gamepad input, settings, transfers, the live backend.

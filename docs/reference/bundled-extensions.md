# Bundled extensions

**Since**: `0.4.0`

Installers carry the official extensions as zips. A committed pin file names each release, and
`just fetch-extensions` downloads and verifies them before a build.

## Pin file

`src-tauri/bundled-extensions.json`:

```json
{
  "version": 1,
  "extensions": [
    { "id": "lapis-hud", "repo": "omgitsyasir/lapis-hud", "tag": "v0.1.0" }
  ]
}
```

- `id`: lowercase letters, digits and `-`; it becomes the file name `<id>.zip`.
- `repo`: `owner/name` on GitHub.
- `tag`: the release tag. Adding an extension is one more entry, no code change.

## Required release assets

Each pinned release must publish `lapis-extension-windows.zip`, `lapis-extension-linux.zip` and
`SHA256SUMS` (`sha256sum` format, one line per zip).

## Fetching

```
just fetch-extensions
node scripts/release/fetch-extensions.ts [--platform windows|linux] [--pins <file>] [--out <dir>]
```

The platform defaults to the current OS. Paths resolve from the repo root. URLs are plain
`https://github.com/<repo>/releases/download/<tag>/<asset>`; no `gh` is needed. `GITHUB_TOKEN`, when set,
is sent to github.com only, to raise rate limits.

## Where files land

`src-tauri/resources/extensions/<id>.zip`, git-ignored (only `.gitkeep` is tracked). `bundle.resources`
in `tauri.conf.json` copies the folder into the app as `extensions/`.

## Verification and idempotency

Every zip is checked against the release's `SHA256SUMS`. A mismatch deletes the partial file and fails the
run; a missing `SHA256SUMS` entry or a non-2xx response also fails, after all pins were tried (exit 1).
A zip already on disk with the expected hash is skipped ("up to date"). Zips of ids no longer pinned are
removed.

## Bumping a pin

Edit `tag` in the JSON, run `just fetch-extensions`, commit the JSON.

## CI

The `release` workflow runs the fetch step on both OSes after `pnpm install` and before the build, so a
bad hash or missing asset fails the release.

## Engine install

From part 03b on, the engine installs these on start through `EngineConfig.bundled_extensions_dir`
(source: bundled; they can be disabled, not uninstalled). Until then they are shipped but not installed.

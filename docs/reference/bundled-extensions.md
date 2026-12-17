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

## Tag prefixes

Several extensions can share one repo, each tagged `<id>-v<semver>` (single-extension repos use a plain
`v<semver>`). Core's resolver (`tag_version`) strips the id prefix and requires a semver right after it, so
`lapis-p2p-` never takes `lapis-p2p-sync-v0.1.0-beta.1`: after `lapis-p2p-` comes `sync-v...`, not a version.
`scripts/tests/bundled-pins.test.ts` checks every pin for this.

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

Edit `tag` in the JSON, run `just fetch-extensions`, commit the JSON. `src-tauri/tests/bundled_extensions.rs` then installs every fetched zip into a real engine and checks it against its expectation: the registry slot (metadata, acquisition, companion, overlay, remote), the installed version matching the pin, and for `lapis-emu-steam` role `emulator`, `emulates: steam`, `prepare: true` and a usable emulator candidate (what the bind UI offers). A service such as `lapis-discord` (`provides: ["service:discord"]`) has no registry slot, so it is checked as an installed, enabled record of kind `Service` with the `library` permission. A new pin needs an entry in that test's `expected` table, or it fails. Without the fetched zips the test skips locally and fails when `CI` is set.

## CI

The `release` workflow runs the fetch step on both OSes after `pnpm install` and before the build, so a
bad hash or missing asset fails the release. The `verify` workflow fetches them too, before `just verify`, so the bundled-extensions test runs on every push.

## Engine install

On start the engine installs or updates these zips through `EngineConfig.bundled_extensions_dir`. The
launcher sets it with `pick_bundled_dir` (`src-tauri/src/bundled_dir.rs`): the app's resource folder
`extensions/` when it exists, else in debug builds `src-tauri/resources/extensions`, else none. A missing
folder installs nothing and is not an error.

- Installed ones have `source: "bundled"`. A new one starts enabled; an update keeps the enabled choice.
- They can be turned off but not uninstalled (`uninstall_extension` refuses with `extension.bundled`).
- Zips that fail (wrong platform, damaged, ...) are reported in `StartupReport.bundled.failed` as
  `{ file, reason }`. The Extensions view lists them in a notice, and each is a warning in the activity drawer.
- The view shows bundled extensions under "Official (bundled)" and everything else under "Added".

## Current pins

| Id | Repo | Tag |
| :-- | :-- | :-- |
| `lapis-meta-steam` | `omgitsyasir/lapis-extensions-official` | `lapis-meta-steam-v0.7.0-beta.1` |
| `lapis-discord` | `omgitsyasir/lapis-extensions-official` | `lapis-discord-v0.1.0-beta.4` |
| `lapis-p2p` | `omgitsyasir/lapis-extensions-official` | `lapis-p2p-v0.2.0-beta.2` |
| `lapis-p2p-sync` | `omgitsyasir/lapis-extensions-official` | `lapis-p2p-sync-v0.1.1-beta.1` |
| `lapis-p2p-friends` | `omgitsyasir/lapis-extensions-official` | `lapis-p2p-friends-v0.1.0-beta.1` |
| `lapis-remote-store` | `omgitsyasir/lapis-extensions-official` | `lapis-remote-store-v0.1.0-beta.2` |
| `lapis-emu-steam` | `omgitsyasir/lapis-emu` | `v0.3.0-beta.2` |
| `lapis-hud` | `omgitsyasir/lapis-hud` | `v0.2.0-beta.1` |

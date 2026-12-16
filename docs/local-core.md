# Building against a local lapis-core

Releases and CI use the `lapis-core` git tag pinned in `src-tauri/Cargo.toml`. To test unreleased core
changes, override it locally with a Cargo `[patch]`.

## Enable

1. Check out `lapis-core` next to the launcher (for example `E:\Projects\Lapis Gaming\lapis-core`, a sibling of `lapis-launcher`).
2. `cp src-tauri/.cargo/config.toml.example src-tauri/.cargo/config.toml`. It is gitignored; never commit it.
   Paths are relative to the directory holding `.cargo/` (`src-tauri/`), hence `../../lapis-core/crates/<crate>`.
3. Build as usual (`just dev`, `cargo check --manifest-path src-tauri/Cargo.toml`).

`lapis-p2p` (from `lapis-extensions-official`) also depends on `lapis-core`; the patch applies to it as
well, so the whole tree uses one local copy.

## Verify

`cargo tree -i lapis-engine --manifest-path src-tauri/Cargo.toml` should show a path source
(for example `E:\Projects\Lapis Gaming\lapis-core\crates\lapis-engine`), not the git tag.

## Disable

Delete `src-tauri/.cargo/config.toml`. Do not commit a `Cargo.lock` that contains path sources: Cargo
rewrites it while the patch is active, so run `git checkout src-tauri/Cargo.lock` (or `git restore`) before committing.

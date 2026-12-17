# Launcher reference

What the launcher exposes, derived from the code: Tauri commands, frontend events and the `LapisApi`
adapter. Releases pin `lapis-core` by git tag (currently `v0.1.0-beta.12`); to build against a local checkout see
[Local lapis-core](../local-core.md).

## Layout

- `commands/<module>.md`: one file per `src-tauri/src/commands/*.rs` module (`engine.md` covers
  `get_engine_status` from `commands/mod.rs`; `p2p.md` and `p2p_offers.md` stay separate; `sync.md` covers
  both `sync.rs` and `sync_remotes.rs` and the host params in `src-tauri/src/host_params.rs`).
- `events.md`: the `engine-event` and `p2p-event` channels and every variant of each.
- `adapter/<interface>.md`: one file per interface `LapisApi` extends (`lapis-api.md` holds the members
  declared on `LapisApi` itself). `adapter/README.md` explains how `src/lib/api.ts` picks Tauri or mock.

- [`bundled-extensions.md`](bundled-extensions.md): the pinned official extensions shipped inside installers.
- [`p2p-daemon.md`](p2p-daemon.md): the supervised daemon's config, `daemon.json` and the sync inbox.
- [`commands/user_identity.md`](commands/user_identity.md) and [`commands/user_documents.md`](commands/user_documents.md): the user identity and what it publishes.
- [`commands/friends.md`](commands/friends.md): friends, invites, requests, blocks and nicknames

## Keychain in a sandbox run

The OS keychain belongs to the account, not to a data folder, and core keeps the user key under fixed names (`lapis-identity` / `user-key`). A debug build started with `LAPIS_DATA_DIR` therefore appends `@<16 hex digits>` (FNV-1a 64 of the folder's path) to every service name it uses, extension secrets included (`src-tauri/src/secret_scope.rs`), so it cannot read or overwrite the real install's entries. Release builds and a debug build on the default folder use the plain names. So does a debug build whose `LAPIS_DATA_DIR` names the app's own data folder (`%APPDATA%\dev.lapis.launcher` on Windows), however the path is written (relative, `..`, either separator, a trailing one, either case on Windows): that run works on the real records, so it needs the real key and must not create a second one. Secrets set in a sandbox run are only visible to runs on the same folder.

## Removed in 0.4.0

The commands `steam_key_status` and `set_steam_key` (and the adapter methods `steamKeyStatus` and `setSteamKey`) are gone, with every `providers.*` error code (`providers.invalidKey`, `providers.configUnreadable`, `providers.writeFailed`). A provider's settings, the Steam Web API key included, are now its `configSchema`: see [`extension_config`](commands/extension_config.md). The engine no longer lists `launcher/identity.json` as the identity's home either: see [identity](commands/identity.md).

## Entry template

Copy this block for each new item:

```md
### `name`

- **Since**: `0.4.0`
- **Params**: name, type, JSON (camelCase) key; skip injected State/AppHandle/Window
- **Result**: type and shape
- **Errors**: codes/messages returned
- **Events**: engine-event / p2p-event variants triggered, or `none`
- **Example**: the adapter call
- **Notes**: side effects, edge cases
```

Fields are spelled Name, Since, Params, Result, Errors, Events, Example, Notes. Event and adapter entries
adapt them (Payload, Emitted by, Signature, Live, Mock). Since rules: existing surfaces are `0.3.0`; new
ones use the next launcher version. `TODO` is allowed in P0 only for fields that cannot be derived.

## Heading convention

`docs-check` parses one thing: a level-3 heading holding only a backticked name.

- commands: `` ### `rust_fn_name` `` in `commands/*.md`
- adapter methods: `` ### `methodName` `` in `adapter/*.md`
- events: `` ### `engine-event` `` per channel and `` ### `engine-event.transferChanged` `` per variant
  (`channel.variantType`) in `events.md`

Each kind is its own namespace; a name documented twice within a kind is an error.

## docs-check

`just docs-check` (`node scripts/docs/check.ts`) enumerates from code: every `#[tauri::command]` fn in
`src-tauri/src` (not `*_tests.rs`), every member of `LapisApi` and the interfaces it extends, the
`EVENT_NAME` channels and the `type` variants of `EngineEvent` and `P2pEvent`. It diffs them against the
headings and prints missing (in code, not docs), stale (in docs, not code) and duplicate names, exiting 1
on any finding. It runs as the last step of `just verify`; unit tests are in `scripts/tests/docs-check.test.ts`.

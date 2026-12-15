# engine commands

Engine connection status, defined in `src-tauri/src/commands/mod.rs`.

### `get_engine_status`

- **Since**: `0.3.0`
- **Params**: none
- **Result**: `EngineStatus` (`src/lib/types.ts`): `{ connected: boolean; error: EngineError | null; report: StartupReport | null; notices: string[] }`. `connected` is true when the engine opened; `error` is the stored open failure; `report` is the startup report (interrupted/committed/failed transfers, launches, extension errors, and `bundled`: `{ installed, updated, failed: [{ file, reason }] }` for the official extensions installed on open). `notices` (since `0.4.0`) are messages for the person that the launcher made while opening, today only that a Steam Web API key from an older launcher could not be carried over to `lapis-meta-steam`; the window adds each to the activity list as a warning once.
- **Errors**: never fails in practice (signature is `Result<_, EngineError>` but always returns `Ok`); an open failure is reported in `error`, not as a rejection.
- **Events**: none
- **Example**: `status: () => invoke('get_engine_status')`
- **Notes**: Read-only; no engine call is made (the legacy key migration that fills `notices` ran when the engine opened: see below). The window calls it to decide whether to show the open-failure screen.

### `engine_features`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `EngineFeatures` (`src/lib/compat-types.ts`): `{ achievementSources: boolean; configPaths: boolean }`. Both are `false` on the pinned core `v0.1.0-beta.5`.
- **Errors**: none (the command cannot fail).
- **Events**: none
- **Example**: `engineFeatures: () => invoke('engine_features')`
- **Notes**: Static; no engine call is made. `achievementSources` flips to `true` when the pinned core gains `AchievementSource` (P3-core-01), `configPaths` when it gains `ConfigPathRule` (P3-core-03). The Add-game wizard shows its Achievement sources and Config files steps only for flags that are `true`.

### Legacy Steam Web API key

Not a command: what happens once when the engine opens. Older launchers wrote `{"webApiKey": "<32 hex>"}` to `<data dir>/extension-data/lapis-meta-steam/config.json`. Before the engine opens, a writable (not read-only) `config.json` holding a valid key is read; the engine writes its own `config.json` read-only, so that file is never taken for a legacy one and the migration runs at most once. After opening, the key is stored with `set_extension_config` only when the extension's schema has a `webApiKey` property that is not `format: "secret"`. Otherwise (a secret, no such property, or the extension not installed) it cannot be kept, since the engine strips secrets and rewrites `config.json` before every sidecar start: a notice (`EngineStatus.notices`) asks the person to enter it again when the extension offers the setting. The legacy file is deleted in every case. The key is never logged, serialised or returned.

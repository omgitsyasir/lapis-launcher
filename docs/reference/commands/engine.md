# engine commands

Engine connection status, defined in `src-tauri/src/commands/mod.rs`.

### `get_engine_status`

- **Since**: `0.3.0`
- **Params**: none
- **Result**: `EngineStatus` (`src/lib/types.ts`): `{ connected: boolean; error: EngineError | null; report: StartupReport | null }`. `connected` is true when the engine opened; `error` is the stored open failure; `report` is the startup report (interrupted/committed/failed transfers, launches, extension errors, and `bundled`: `{ installed, updated, failed: [{ file, reason }] }` for the official extensions installed on open).
- **Errors**: never fails in practice (signature is `Result<_, EngineError>` but always returns `Ok`); an open failure is reported in `error`, not as a rejection.
- **Events**: none
- **Example**: `status: () => invoke('get_engine_status')`
- **Notes**: Read-only; no engine call is made. The window calls it to decide whether to show the open-failure screen.

### `engine_features`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `EngineFeatures` (`src/lib/compat-types.ts`): `{ achievementSources: boolean; configPaths: boolean }`. Both are `false` on the pinned core `v0.1.0-beta.5`.
- **Errors**: none (the command cannot fail).
- **Events**: none
- **Example**: `engineFeatures: () => invoke('engine_features')`
- **Notes**: Static; no engine call is made. `achievementSources` flips to `true` when the pinned core gains `AchievementSource` (P3-core-01), `configPaths` when it gains `ConfigPathRule` (P3-core-03). The Add-game wizard shows its Achievement sources and Config files steps only for flags that are `true`.

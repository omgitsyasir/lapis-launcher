# ConfigPathsApi

Config path rules and the dry run. Source: `src/lib/config-path-types.ts`; live: `tauri-config-paths.ts`; mock: `mock-config-paths.ts` (checks in `src/lib/config-path-logic.ts`).

### `setConfigPaths`

- **Since**: `0.4.0`
- **Signature**: `setConfigPaths(gameId: string, rules: ConfigPathRule[]): Promise<GameEntity>`
- **Params**: `gameId`; `rules`: `{ path, snapshot }[]`.
- **Result**: The game with `configPaths` set.
- **Errors**: `rules.invalidPattern`, `rules.tooWide`, `game.running`, `saves.restorePending`, `game.notFound`. Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: `gameChanged`.
- **Live**: [`set_config_paths`](../commands/config_paths.md#set_config_paths) with `{ gameId, rules }`; the result goes through `withUrls`.
- **Mock**: Makes the engine's checks in the engine's order (`configPathProblem`): more than 32 rules, then per rule the pattern (a store variable says `store variables can't name config files`), a wildcard in a folder segment of a snapshotted rule, width (anchor-aware since core v0.1.0-beta.8, e.g. `%DOCUMENTS%/My Games/*.ini`; a file name of only `*` counts as the whole folder; `src/lib/wide-rule.ts`) and a duplicate path; then `game.notFound`, then `game.running` (`Running` or `Suspended`, message `Close the game first.`). Stores the rules on the game and emits `gameChanged`. The mock has no restore-pending state, so `saves.restorePending` never occurs.
- **Notes**: Replaces the whole list. The Edit Game dialog saves it as the part `Config paths`; the wizard's Apply writes it after the achievement sources.

### `testConfigPath`

- **Since**: `0.4.0`
- **Signature**: `testConfigPath(gameId: string, rule: ConfigPathRule): Promise<ConfigPathTest>`
- **Params**: `gameId`; `rule`: `{ path, snapshot }`.
- **Result**: `{ matchedFiles, totalBytes }`, files sorted.
- **Errors**: `rules.invalidPattern`, `rules.tooWide` for the one rule, `game.notFound`.
- **Events**: None.
- **Live**: [`test_config_path`](../commands/config_paths.md#test_config_path) with `{ gameId, rule }`.
- **Mock**: Deterministic. A path under `{InstallDir}` matches with `{InstallDir}` read as `C:/Games/Preview`: one file of 2048 bytes without a wildcard; two files of 3072 bytes when the file name has a wildcard (each `*` or `?` read as `a`, then `b`). A path containing `missing`, or not under `{InstallDir}`, matches nothing (`[]`, 0 bytes). Allowed while the game runs.
- **Notes**: Records nothing.

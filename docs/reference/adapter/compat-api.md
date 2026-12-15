# CompatApi

Compatibility probe and save-path suggestions. Source: `src/lib/compat-types.ts`; live: `tauri-compat.ts`; mock: `mock-compat.ts` (fixtures in `src/lib/mock/compat-fixtures.ts`).

### `probeGame`

- **Since**: `0.3.0`
- **Signature**: `probeGame(gameId: string): Promise<CompatProbe | null>`
- **Params**: `gameId`.
- **Result**: The probe stored on the game, or `null`. Runs no probe.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None.
- **Live**: No dedicated command: [`get_game`](../commands/library.md#get_game) with `{ id: gameId }`, then `probeOf(game)` from `wire-map.ts`.
- **Mock**: Returns the game's `probe` field (seeded for sample games); `null` for an unknown game instead of rejecting.
- **Notes**: None.

### `rescanGame`

- **Since**: `0.3.0`
- **Signature**: `rescanGame(gameId: string): Promise<CompatProbe>`
- **Params**: `gameId`; installed-here games only.
- **Result**: A fresh probe.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: game.notInstalled. Mock: `game.notFound`, `game.notInstalled`.
- **Events**: Mock: `gameChanged`.
- **Live**: [`probe_game_folder`](../commands/compat.md#probe_game_folder) with `{ target: { gameId } }`
- **Mock**: Replaces the probe with a fixture (or a generic one).
- **Notes**: None.

### `probeFolder`

- **Since**: `0.3.0`
- **Signature**: `probeFolder(path: string): Promise<CompatProbe>`
- **Params**: `path`: any folder.
- **Result**: A probe.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Mock: a blank path gives `game.notInstalled`.
- **Events**: None.
- **Live**: [`probe_game_folder`](../commands/compat.md#probe_game_folder) with `{ target: { path } }`
- **Mock**: Always the fixed `FOLDER_PROBE`.
- **Notes**: None.

### `suggestSavePaths`

- **Since**: `0.3.0`
- **Signature**: `suggestSavePaths(gameId: string): Promise<SaveSuggestions>`
- **Params**: `gameId`.
- **Result**: Suggested save rules.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Mock: `game.notFound`.
- **Events**: None.
- **Live**: [`suggest_save_paths`](../commands/compat.md#suggest_save_paths) with `{ gameId }`
- **Mock**: Fixtures by game.
- **Notes**: None.

### `processorStatus`

- **Since**: `0.3.0`
- **Signature**: `processorStatus(gameId: string): Promise<ProcessorStatus | null>`
- **Params**: `gameId`.
- **Result**: The processor's status, or `null`.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None.
- **Live**: No dedicated command: [`get_game`](../commands/library.md#get_game) with `{ id: gameId }`, then `processorStatusOf(game)`.
- **Mock**: Returns the stored `processor.status`; `null` for an unknown game.
- **Notes**: Declared on `CompatApi` but implemented next to the other compat calls in `tauriCompat`.

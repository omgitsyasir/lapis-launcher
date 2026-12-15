# compat commands

Game folder probing and save-path suggestions (adapter: `src/lib/adapter/tauri-compat.ts`).

### `probe_game_folder`

- **Since**: `0.3.0`
- **Params**: `target`: `ProbeTarget` (engine enum), `target`: `{ gameId }` or `{ path }`
- **Result**: `GameProbe`, TS `CompatProbe` (`src/lib/compat-types.ts`)
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `gameChanged` is possible when probing by game id (the engine stores and announces the probe); otherwise none
- **Example**: ``invoke<CompatProbe>('probe_game_folder', { target: { gameId } })` (`rescanGame`); `{ target: { path } }` (`probeFolder`)`
- **Notes**: Async; delegates straight to `LapisEngine::probe_game_folder`. With a game id the engine stores the result on the game, with a path it is a one-off scan. `probeGame` in the adapter does not call this; it uses `game_probe`. Error codes are defined by lapis-engine (not in this repo): TODO.

### `suggest_save_paths`

- **Since**: `0.3.0`
- **Params**: `game_id`: `Uuid`, `gameId`
- **Result**: `SaveSuggestions` (`src/lib/compat-types.ts`)
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke('suggest_save_paths', { gameId })``
- **Notes**: Async, read-only suggestion list from the engine; nothing is saved until `set_game_save_paths`. Engine error codes: TODO.

### `game_probe`

- **Since**: `0.4.0`
- **Params**: `game_id`: `Uuid`, `gameId`
- **Result**: `GameProbe | null`, TS `CompatProbe | null`; `null` for an unknown game or one never probed
- **Errors**: `EngineError` (`{code, message, notices?}`); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke<CompatProbe | null>('game_probe', { gameId })`` (`probeGame`)
- **Notes**: Async, read-only; returns the probe stored on the game without running one.

# processor commands

The executable processor: its tools, per-game settings and cache (types: `src/lib/processor-types.ts`; adapter: `tauri-compat.ts`).

### `processor_settings`

- **Since**: `0.3.0`
- **Params**: none
- **Result**: `ProcessorSettings`
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke('processor_settings')``
- **Notes**: Reads the global settings.

### `set_processor_settings`

- **Since**: `0.3.0`
- **Params**: `settings`: `ProcessorSettings`, `settings`
- **Result**: `void`
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke('set_processor_settings', { settings })``
- **Notes**: Replaces the global settings. Engine validation codes: TODO.

### `set_game_processor`

- **Since**: `0.3.0`
- **Params**: `game_id`: `Uuid`, `gameId`; `config`: `GameProcessorConfig`, `config`
- **Result**: `GameEntity` (`src/lib/types.ts`)
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `gameChanged` possible
- **Example**: ``shown(await invoke<GameEntity>('set_game_processor', { gameId, config }))``
- **Notes**: Per-game processor config. Artwork paths are made absolute against the engine media root (`absolutize`); the adapter then converts them to asset URLs with `withUrls` (`shown` in `tauri-compat.ts`).

### `rerun_processor`

- **Since**: `0.3.0`
- **Params**: `game_id`: `Uuid`, `gameId`
- **Result**: `ProcessorRecord`
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `processorStarted`, `processorFinished` (trigger `rerun`)
- **Example**: ``invoke('rerun_processor', { gameId })``
- **Notes**: Runs the processor tool on demand and may take a while; failures are recorded in the returned record (`status`), engine codes: TODO.

### `clear_processor_cache`

- **Since**: `0.3.0`
- **Params**: `game_id`: `Uuid`, `gameId`
- **Result**: `GameEntity` (`src/lib/types.ts`)
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `gameChanged` possible
- **Example**: ``shown(await invoke<GameEntity>('clear_processor_cache', { gameId }))``
- **Notes**: Discards the cached processed output. Artwork paths are made absolute against the engine media root (`absolutize`); the adapter then converts them to asset URLs with `withUrls`.

### `processor_status`

- **Since**: `0.4.0`
- **Params**: `game_id`: `Uuid`, `gameId`
- **Result**: `ProcessorStatus | null` (`src/lib/processor-types.ts`); `null` for an unknown game
- **Errors**: `EngineError` (`{code, message}`); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke<ProcessorStatus | null>('processor_status', { gameId })`` (`processorStatus`)
- **Notes**: Async, read-only; returns only the status, not the whole game.

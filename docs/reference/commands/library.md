# library commands

Games, and starting and stopping them (types: `src/lib/types.ts`).

### `list_games`

- **Since**: `0.3.0`
- **Params**: none
- **Result**: `Vec<GameEntity>`
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``(await invoke<GameEntity[]>('list_games')).map(withUrls)``
- **Notes**: Artwork paths are made absolute against the engine media root (`absolutize`); the adapter then converts them to asset URLs with `withUrls`.

### `get_game`

- **Since**: `0.3.0`
- **Params**: `id`: `Uuid`, `id`
- **Result**: `Option<GameEntity>`; `null` if no such game
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke<GameEntity | null>('get_game', { id })`, then `withUrls``
- **Notes**: Artwork paths are made absolute against the engine media root (`absolutize`); the adapter then converts them to asset URLs with `withUrls`.

### `launch_game`

- **Since**: `0.3.0`
- **Params**: `request`: `LaunchRequestDto`, `request` (`LaunchRequest`: `{ gameId, action?, ... }`)
- **Result**: `LaunchResult` (`types.ts`; carries `notices`)
- **Errors**: `emulator.packageTooOld` (the game is bound to an emulator pack that does not declare `overlay.prepare`), errors from the engine launch (e.g. `overlay.protectedTitle`, `game.suspendUnsupported`; others: TODO); plus `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `gameStarted`, `gameStateChanged`, later `gameExited`; `processorStarted`/`processorFinished` if the processor runs
- **Example**: ``invoke('launch_game', { request })``
- **Notes**: Before launching, an existing emulator binding is looked at once (`emulator_build::refresh`; no-op when none). The check exists only for bindings made before packs prepared their own settings: a prepare pack's binding that still holds files is stored once without them (a binding with none is left untouched), and a binding to a pack that does not declare `overlay.prepare` fails the launch with `emulator.packageTooOld` (nothing is rewritten; the player updates the pack or clears the emulator). The launcher generates no emulator files. A refresh failure aborts the launch.

### `stop_game`

- **Since**: `0.3.0`
- **Params**: `game_id`: `Uuid`, `gameId`
- **Result**: `void`
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `gameStateChanged`, `gameExited` as the process ends
- **Example**: ``invoke('stop_game', { gameId })``
- **Notes**: Asks the engine to stop the running game.

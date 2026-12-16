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
- **Errors**: errors from rebuilding an emulator binding (see `bind_emulator` codes, e.g. `extension.notUsable`, `emulator.protected`) and from the engine launch (e.g. `overlay.protectedTitle`, `game.suspendUnsupported`; others: TODO); plus `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `gameStarted`, `gameStateChanged`, later `gameExited`; `processorStarted`/`processorFinished` if the processor runs
- **Example**: ``invoke('launch_game', { request })``
- **Notes**: Before launching, an existing emulator binding is brought up to date (`emulator_build::refresh`; no-op when none or when the data dir is unknown). A legacy pack's binding is rebuilt with the current identity, DLC and achievements. A pack that declares `overlay.prepare` is not rebuilt (the pack writes its own settings at launch): a binding with no extra files is left untouched, and one that still holds files from before is stored once without them. A refresh failure aborts the launch.

### `stop_game`

- **Since**: `0.3.0`
- **Params**: `game_id`: `Uuid`, `gameId`
- **Result**: `void`
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `gameStateChanged`, `gameExited` as the process ends
- **Example**: ``invoke('stop_game', { gameId })``
- **Notes**: Asks the engine to stop the running game.

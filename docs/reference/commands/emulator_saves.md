# emulator_saves commands

Where an emulated game keeps its saves, and the global per-game/shared mode (types: `src/lib/install-types.ts`).

### `emulator_save_dir`

- **Since**: `0.3.0`
- **Params**: `game_id`: `Uuid`, `gameId`
- **Result**: `EmulatorSaveDir` (`{ path, exists, mode }`)
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke('emulator_save_dir', { gameId })``
- **Notes**: Read-only; `exists` is false until the first launch with the emulator creates the folder.

### `open_emulator_save_dir`

- **Since**: `0.3.0`
- **Params**: `game_id`: `Uuid`, `gameId`
- **Result**: `void`
- **Errors**: `path.notFolder` (folder does not exist yet: "The saves folder is made at the first launch with the emulator.", or the path is not a directory), `path.openFailed` ("The folder could not be opened."); plus `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke('open_emulator_save_dir', { gameId })``
- **Notes**: Spawns the OS file manager (`explorer`, `open` or `xdg-open`) on the folder and does not wait. Only existing directories are opened, never files or programs.

### `emulator_saves_mode`

- **Since**: `0.3.0`
- **Params**: none
- **Result**: `EmulatorSaves` (`'perGame' | 'shared'`)
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke('emulator_saves_mode')``
- **Notes**: Reads the engine-wide setting.

### `set_emulator_saves_mode`

- **Since**: `0.3.0`
- **Params**: `mode`: `EmulatorSaves`, `mode` (`'perGame' | 'shared'`)
- **Result**: `void`
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke('set_emulator_saves_mode', { mode })``
- **Notes**: Persists the engine-wide setting. Engine validation codes: TODO.

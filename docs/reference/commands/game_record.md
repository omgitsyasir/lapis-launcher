# game_record commands

A game's record: adding a catalogue game, relinking its id, and its install folder (adapter: `tauri.ts`; types: `install-types.ts`).

### `add_catalog_game`

- **Since**: `0.3.0`
- **Params**: `canonical_id`: `String`, `canonicalId`; `title`: `String`, `title`
- **Result**: `GameEntity` (`src/lib/types.ts`)
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `gameChanged` possible
- **Example**: ``withUrls(await invoke<GameEntity>('add_catalog_game', { canonicalId, title }))``
- **Notes**: Adds a game with no install folder from a catalogue entry. Validation codes are the engine's: TODO. Artwork paths are made absolute against the engine media root (`absolutize`); the adapter then converts them to asset URLs with `withUrls`.

### `relink_game`

- **Since**: `0.3.0`
- **Params**: `game_id`: `Uuid`, `gameId`; `canonical_id`: `String`, `canonicalId`
- **Result**: `GameEntity` (`src/lib/types.ts`)
- **Errors**: engine codes documented in `install-types.ts`: `game.invalidId`, `game.idInUse`, `game.running`, `metadata.busy`, `transfer.active`; plus `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `gameChanged`
- **Example**: ``withUrls(await invoke<GameEntity>('relink_game', { gameId, canonicalId }))``
- **Notes**: Changes the game's canonical store id. Artwork paths are made absolute against the engine media root (`absolutize`); the adapter then converts them to asset URLs with `withUrls`.

### `set_install_dir`

- **Since**: `0.3.0`
- **Params**: `game_id`: `Uuid`, `gameId`; `path`: `Option<PathBuf>`, `path` (`string | null`)
- **Result**: `GameEntity` (`src/lib/types.ts`)
- **Errors**: `game.invalidInstallDir`, `game.installDirTaken` (per `install-types.ts`); plus `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `gameChanged`
- **Example**: ``withUrls(await invoke<GameEntity>('set_install_dir', { gameId, path }))``
- **Notes**: `null` forgets the folder. Artwork paths are made absolute against the engine media root (`absolutize`); the adapter then converts them to asset URLs with `withUrls`.

### `recalculate_install_size`

- **Since**: `0.3.0`
- **Params**: `game_id`: `Uuid`, `gameId`
- **Result**: `u64` bytes (`number`)
- **Errors**: `game.notInstalled` (per `install-types.ts`); plus `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `gameChanged` possible
- **Example**: ``invoke('recalculate_install_size', { gameId })``
- **Notes**: Walks the install folder in the engine; may be slow on large installs.

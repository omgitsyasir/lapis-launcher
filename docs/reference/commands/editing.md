# editing commands

Adding a local game and editing its launch actions and save rules (adapter: `tauri.ts`).

### `add_local_game`

- **Since**: `0.3.0`
- **Params**: `input`: `AddGameInput`, `input` (`{ title, installDir, canonicalId? }`)
- **Result**: `GameEntity` (`src/lib/types.ts`)
- **Errors**: `library.invalidTitle` (blank title after trim, "Give the game a title."), `library.invalidCanonicalId` (unparseable store id, "A store id looks like steam:1740300."); plus `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `gameChanged` possible (engine announces the new game)
- **Example**: ``withUrls(await invoke<GameEntity>('add_local_game', { input }))``
- **Notes**: Title, `installDir` and `canonicalId` are trimmed; a blank `canonicalId` means none. The game is created with no actions, ROMs, save paths or metadata. Artwork paths are made absolute against the engine media root (`absolutize`); the adapter then converts them to asset URLs with `withUrls`.

### `set_game_actions`

- **Since**: `0.3.0`
- **Params**: `game_id`: `Uuid`, `gameId`; `actions`: `Vec<LaunchAction>`, `actions`
- **Result**: `GameEntity` (`src/lib/types.ts`)
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `gameChanged` possible
- **Example**: ``withUrls(await invoke<GameEntity>('set_game_actions', { gameId, actions }))``
- **Notes**: Replaces the whole action list. Validation is the engine's (codes: TODO). Artwork paths are made absolute against the engine media root (`absolutize`); the adapter then converts them to asset URLs with `withUrls`.

### `set_game_save_paths`

- **Since**: `0.3.0`
- **Params**: `game_id`: `Uuid`, `gameId`; `rules`: `Vec<SavePathRule>`, `rules`
- **Result**: `GameEntity` (`src/lib/types.ts`)
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `gameChanged` possible
- **Example**: ``withUrls(await invoke<GameEntity>('set_game_save_paths', { gameId, rules }))``
- **Notes**: Replaces the whole save-rule list. Artwork paths are made absolute against the engine media root (`absolutize`); the adapter then converts them to asset URLs with `withUrls`.

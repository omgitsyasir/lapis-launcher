# metadata commands

Asking a metadata provider about one game (types: `RefreshResult` in `src/lib/edit-types.ts`).

### `refresh_metadata`

- **Since**: `0.3.0`
- **Params**: `game_id`: `Uuid`, `gameId`; `replace`: `bool`, `replace`
- **Result**: `RefreshResult` (`{ game, provider, skipped }`)
- **Errors**: `metadata.busy` while a refresh for the game is running (documented in `install-types.ts`); others are the engine's: TODO; plus `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `gameChanged` expected
- **Example**: ``invoke<RefreshResult>('refresh_metadata', { gameId, replace })`, then `{ ...result, game: withUrls(result.game) }``
- **Notes**: `replace` true overwrites existing fields; language is left to the engine (`None`). Network call, can be cancelled with `cancel_metadata_refresh`. Artwork paths in `result.game` are made absolute.

### `cancel_metadata_refresh`

- **Since**: `0.3.0`
- **Params**: `game_id`: `Uuid`, `gameId`
- **Result**: `bool`: whether a refresh was running and was cancelled
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke('cancel_metadata_refresh', { gameId })``
- **Notes**: Returns false when nothing was in flight.

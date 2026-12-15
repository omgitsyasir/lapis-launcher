# details commands

The detail view's data for one game (adapter: `src/lib/adapter/tauri.ts`).

### `game_details`

- **Since**: `0.3.0`
- **Params**: `canonical_id`: `String`, `canonicalId`
- **Result**: `Option<GameDetails>` (`src/lib/media-types.ts` `GameDetails`) or `null`
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke<GameDetails | null>('game_details', { canonicalId })``
- **Notes**: Returns `null` (not an error) when the media root is unknown or no library game has that canonical id (string compare of `canonical_id.to_string()`). Otherwise loads the game list and its achievements and maps them with `to_details`. The adapter runs `mapAssets(found, assetUrl)` to turn paths into URLs.

Since `0.4.0` the review rating source and the DLC ids follow the game's own canonical namespace: a `steam:` game uses the `steam` rating and `steam:` DLC ids, a `gog:` game the `gog` rating and `gog:` DLC ids; DLC ids in another namespace map to app id `0`.

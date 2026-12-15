# LibraryEditApi

Adding and editing games, metadata refresh and the Steam key. Source: `src/lib/edit-types.ts`; live: `tauri.ts`; mock: `mock-edit.ts`.

### `pickFolder`

- **Since**: `0.3.0`
- **Signature**: `pickFolder(): Promise<string | null>`
- **Params**: none
- **Result**: The folder picked, or `null` if cancelled.
- **Errors**: Never rejects.
- **Events**: None.
- **Live**: No command, client-side: `open({directory: true})` from `@tauri-apps/plugin-dialog`.
- **Mock**: Always `C:\Games\Preview Game`.
- **Notes**: None.

### `addLocalGame`

- **Since**: `0.3.0`
- **Signature**: `addLocalGame(input: AddGameInput): Promise<GameEntity>`
- **Params**: `input`: `title`, `installDir`, optional `canonicalId`.
- **Result**: The new game (state `Staged`).
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: game.invalidInstallDir, game.installDirTaken, game.exists. Mock: `library.invalidTitle`, `game.invalidInstallDir` (not absolute, contains `..` or `.lapis-staging`), `game.installDirTaken`, `library.invalidCanonicalId`, `game.exists`.
- **Events**: Mock: `gameStateChanged` (Staged).
- **Live**: [`add_local_game`](../commands/editing.md#add_local_game) with `{ input }`; result passed through withUrls (artwork paths become asset URLs via `convertFileSrc`)
- **Mock**: The id defaults to `local:<slug>`. The game starts with no actions.
- **Notes**: None.

### `setGameActions`

- **Since**: `0.3.0`
- **Signature**: `setGameActions(gameId: string, actions: LaunchAction[]): Promise<GameEntity>`
- **Params**: `gameId`; `actions`.
- **Result**: The updated game.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: game.running, library.invalidAction. Mock: `game.running`; `library.invalidAction` for a blank name or executable.
- **Events**: Mock: `gameChanged`; plus `gameStateChanged` (Installed) when a Staged or Broken game gains actions.
- **Live**: [`set_game_actions`](../commands/editing.md#set_game_actions) with `{ gameId, actions }`; result passed through withUrls (artwork paths become asset URLs via `convertFileSrc`)
- **Mock**: A Staged or Broken game with actions becomes `Installed` and playable.
- **Notes**: None.

### `setGameSavePaths`

- **Since**: `0.3.0`
- **Signature**: `setGameSavePaths(gameId: string, rules: SavePathRule[]): Promise<GameEntity>`
- **Params**: `gameId`; `rules`.
- **Result**: The updated game.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: game.running, library.invalidSavePath. Mock: `game.running`; `library.invalidSavePath` for an empty path or an include pattern containing a slash or `{Store`.
- **Events**: Mock: `gameChanged`.
- **Live**: [`set_game_save_paths`](../commands/editing.md#set_game_save_paths) with `{ gameId, rules }`; result passed through withUrls (artwork paths become asset URLs via `convertFileSrc`)
- **Mock**: Stores a clone of the rules.
- **Notes**: None.

### `refreshMetadata`

- **Since**: `0.3.0`
- **Signature**: `refreshMetadata(gameId: string, replace: boolean): Promise<RefreshResult>`
- **Params**: `gameId`; `replace`: overwrite existing fields instead of only filling blanks.
- **Result**: `RefreshResult` (`game`, `provider`, `skipped`).
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: metadata.busy, metadata.noProvider, metadata.cancelled. Mock: `metadata.busy` while one runs; `metadata.noProvider` for non-`steam:` ids; `metadata.cancelled` when cancelled.
- **Events**: Mock: `gameChanged`.
- **Live**: [`refresh_metadata`](../commands/metadata.md#refresh_metadata) with `{ gameId, replace }`; `result.game` goes through withUrls
- **Mock**: Takes 1.5 s, then fills the description and short description with fixed text; provider is `lapis-meta-steam`.
- **Notes**: Cancel with `cancelMetadataRefresh`.

### `cancelMetadataRefresh`

- **Since**: `0.3.0`
- **Signature**: `cancelMetadataRefresh(gameId: string): Promise<boolean>`
- **Params**: `gameId`.
- **Result**: `true` when a running refresh was cancelled.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: The pending `refreshMetadata` rejects with `metadata.cancelled`.
- **Live**: [`cancel_metadata_refresh`](../commands/metadata.md#cancel_metadata_refresh) with `{ gameId }`
- **Mock**: Clears the timer and rejects the pending refresh; `false` when none runs.
- **Notes**: None.

### `steamKeyStatus`

- **Since**: `0.3.0`
- **Signature**: `steamKeyStatus(): Promise<ProviderKeyStatus>`
- **Params**: none
- **Result**: `{configured}`.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None.
- **Live**: [`steam_key_status`](../commands/providers.md#steam_key_status) with no args
- **Mock**: A boolean in memory, starting false.
- **Notes**: The key itself is never readable.

### `setSteamKey`

- **Since**: `0.3.0`
- **Signature**: `setSteamKey(key: string): Promise<ProviderKeyStatus>`
- **Params**: `key`: write-only; an empty string clears it.
- **Result**: `{configured}`.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: providers.invalidKey. Mock: `providers.invalidKey` unless empty or 32 hex digits.
- **Events**: None.
- **Live**: [`set_steam_key`](../commands/providers.md#set_steam_key) with `{ key }`
- **Mock**: Stores only whether a key is set.
- **Notes**: None.

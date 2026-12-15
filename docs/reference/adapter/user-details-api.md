# UserDetailsApi

Player-edited titles, text and media. Source: `src/lib/user-types.ts`; live: `tauri.ts`; mock: `mock-details.ts` (checks from `src/lib/user-details-check.ts`).

### `setUserDetails`

- **Since**: `0.3.0`
- **Signature**: `setUserDetails(gameId: string, input: UserDetailsInput): Promise<GameEntity>`
- **Params**: `gameId`; `input`: text fields plus media inputs (`keep`, `url`, `stored`, or a picked source).
- **Result**: The updated game with `user` and `effective`.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: game.invalidDetails. Mock: `game.invalidDetails` for failed checks, a `stored` path naming no existing copy, or an empty source.
- **Events**: Mock: `gameChanged`.
- **Live**: [`set_user_details`](../commands/user_details.md#set_user_details) with `{ gameId, input }`; result passed through withUrls (artwork paths become asset URLs via `convertFileSrc`)
- **Mock**: A picked file path is kept as it is (no copy); omitted screenshot and trailer lists are cleared, as in the engine.
- **Notes**: None.

### `setTitle`

- **Since**: `0.3.0`
- **Signature**: `setTitle(gameId: string, title: string): Promise<GameEntity>`
- **Params**: `gameId`; `title`.
- **Result**: The updated game.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: game.invalidDetails. Mock: the same.
- **Events**: Mock: `gameChanged`.
- **Live**: [`set_title`](../commands/user_details.md#set_title) with `{ gameId, title }`; result passed through withUrls (artwork paths become asset URLs via `convertFileSrc`)
- **Mock**: Trims and stores.
- **Notes**: None.

### `pickImageFile`

- **Since**: `0.3.0`
- **Signature**: `pickImageFile(): Promise<string | null>`
- **Params**: none
- **Result**: An image path, or `null` if cancelled.
- **Errors**: Never rejects.
- **Events**: None.
- **Live**: No command, client-side: `open()` filtered to png, jpg, jpeg, webp, gif, ico.
- **Mock**: Cycles through the bundled cover SVGs.
- **Notes**: None.

### `openMediaFolder`

- **Since**: `0.3.0`
- **Signature**: `openMediaFolder(gameId: string): Promise<void>`
- **Params**: `gameId`.
- **Result**: Resolves when opened.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None.
- **Live**: [`open_media_folder`](../commands/user_details.md#open_media_folder) with `{ gameId }`
- **Mock**: Does nothing and never rejects (no game check).
- **Notes**: None.

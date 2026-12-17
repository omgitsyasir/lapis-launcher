# GameExtensionSettingsApi

One extension's settings for one game: the keys the game sets itself. Any key a game leaves out inherits the extension's own config (`ExtensionConfigApi`). Source: `src/lib/extension-types.ts`; live: `adapter/tauri-discord.ts`; mock: `adapter/mock-game-settings.ts`. The only user so far is the Discord tab (`stores/discord.svelte.ts`, `components/discord/DiscordGameTab.svelte`, saved through `stores/game-edit.svelte.ts`).

## Discord presence

The bundled `lapis-discord` service (kind `Service`) keeps its defaults in its extension config and a game's overrides here. Every option is a key of `DiscordSettings` (`src/lib/discord-types.ts`; defaults in `discord-defaults.ts`, labels and explanations in `discord-options.ts`). The window reads a stored object with `parseDiscordSettings` / `parseDiscordOverrides` (`discord-parse.ts`), which drop unknown keys and bad values, and works out what the profile shows with `previewModel` (`discord-preview.ts`). The section appears in Settings only while `lapis-discord` is installed, enabled and without a problem (read from the extension list, not the registry: a service that provides no capability key is never listed there); Edit Game gets a Discord tab (shown only then) from `DiscordGameTab`, a controlled editor of the draft `EditDraft.discord` (`null` while unread or unavailable); the dialog saves it as the part `Discord settings` with its Save button, like every other tab. Game detail's Play menu launches with the run attribute `{ private: 'true' }`.

The stored format is `lapis-discord`'s own schemas, and core refuses a save that breaks them, so the window keeps to them: `smallImageText` defaults to `Lapis` and `largeImageText` to `{title}`; `applicationId` is empty or 17 to 20 digits and exists only per game (it is never read from or written to the defaults config, `defaultsPayload`); custom button links start with `https://` (the hint names the button); each `steamKeys` entry is at most 64 characters; `memberList` may be `appName`. Options the extension has beyond the common ones sit under Advanced (`largeImageText`, and for one game `applicationId`). `{achievements}` previews as `12/40` and leaves no text for a game without achievements (`achievementsText`; the case table is `scripts/tests/discord-achievements.test.ts`, which the extension mirrors).

Settings > Discord shows a status chip from `discordStatus` (`Connected · showing`, `Connected · hidden`, `Discord not running`; `Extension not running` or `not installed` when it cannot be asked), read when the section opens and updated on `statusChanged`. A problem is a row, with a fix by exact code: `discord.application-id-missing` opens the preview game (Edit > Discord > Advanced sets its application id); `discord.library-missing` (an older `lapis-discord`; permissions are approved at install, never granted at runtime) offers Update the Discord extension, which opens Extensions to update or reinstall it; `discord.invalid-setting` and unknown codes show the message only. The store is `stores/discord.svelte.ts`, the wording in `discord-status.ts`.

A refused write (`extension.invalidGameSettings`) carries `data.paths`; Edit Game names the failing fields in the part's message. The Discord store re-reads on `gameExtensionSettingsChanged` and `extensionConfigChanged`.

### `gameExtensionSettings`

- **Since**: `0.4.0`
- **Signature**: `gameExtensionSettings(gameId: string, extensionId: string): Promise<Record<string, unknown>>`
- **Params**: `gameId`; `extensionId`.
- **Result**: The keys the game sets itself; `{}` when it sets none.
- **Errors**: `game.notFound`; `extension.notFound`; `extension.noGameSettings`.
- **Events**: None.
- **Live**: [`game_extension_settings`](../commands/game_extension_settings.md#game_extension_settings)
- **Mock**: An in-memory map by game and extension id (any case); nothing survives a reload.
- **Notes**: The mock does not check the keys against an extension schema.

### `setGameExtensionSettings`

- **Since**: `0.4.0`
- **Signature**: `setGameExtensionSettings(gameId: string, extensionId: string, values: Record<string, unknown>): Promise<Record<string, unknown>>`
- **Params**: `gameId`; `extensionId`; `values`: the whole set of the game's own keys (it replaces the stored one; `{}` means every key inherits the default).
- **Result**: What is stored now.
- **Errors**: `game.notFound`; `extension.notFound`; `extension.noGameSettings`; `extension.invalidGameSettings` (`data.paths`). Mock: `extension.invalidConfig` when `values` is not an object.
- **Events**: `gameExtensionSettingsChanged`.
- **Live**: [`set_game_extension_settings`](../commands/game_extension_settings.md#set_game_extension_settings)
- **Mock**: Replaces the map entry; an empty object removes it.
- **Notes**: Edit Game's Save sends the draft's overrides (only the keys the person customised) when they differ from what was read on open; an untouched tab saves nothing.

### `effectiveGameExtensionSettings`

- **Since**: `0.4.0`
- **Signature**: `effectiveGameExtensionSettings(gameId: string, extensionId: string): Promise<Record<string, unknown>>`
- **Params**: `gameId`; `extensionId`.
- **Result**: The game's keys laid over the extension's own config.
- **Errors**: `game.notFound`; `extension.notFound`; `extension.noGameSettings`.
- **Events**: None.
- **Live**: [`effective_game_extension_settings`](../commands/game_extension_settings.md#effective_game_extension_settings)
- **Mock**: The game's own keys (the mock has no extension schema to merge).
- **Notes**: For previews; nothing in the window calls it yet.

### `discordStatus`

- **Since**: `0.4.0`
- **Signature**: `discordStatus(): Promise<DiscordStatus>`
- **Params**: None.
- **Result**: `{ discord: 'connected' | 'disconnected', showing: boolean, problem?: { code, message }, extension: 'running' | 'notRunning' | 'notInstalled' }`.
- **Errors**: Live: a missing or stopped extension is a state (`extension`), not an error; any other failure rejects with an `EngineError`. Mock: none.
- **Events**: None. `extensionNotification` with `method: 'statusChanged'` and the same shape (without `extension`) follows.
- **Live**: [`discord_status`](../commands/discord_status.md#discord_status)
- **Mock**: Connected and showing while the config's `enabled` is not `false` and `privacy` is not `off`, otherwise connected and hidden; with `?discord=no-app-id` it is disconnected with the problem `discord.application-id-missing`. A config save that changes the status emits `statusChanged`.
- **Notes**: Source: `src/lib/discord-types.ts` (`DiscordStatusApi`); live: `adapter/tauri-discord.ts`; mock: `adapter/mock-discord.ts`.

### `presenceText`

- **Since**: `0.4.0`
- **Signature**: `presenceText(gameId: string, language: string): Promise<PresenceTextDto | null>`
- **Params**: `gameId` is the game's id; `language` a BCP 47 tag (the preview asks for `en`: the launcher has no UI language yet).
- **Result**: `{ provider, format, language, tokens, fallback?: { language, tokens }, fetchedAtMs, maxAgeSeconds } | null`: the texts for the game's Steam `#token` status, `null` when no provider has any.
- **Errors**: `game.notFound`, `engine.invalidLanguageTag`. Mock: `game.notFound` only.
- **Events**: None.
- **Live**: [`presence_text`](../commands/presence_text.md#presence_text)
- **Mock**: The first Steam game of the library (a real `mock_dumps` game when the dev server has them) has a `steam-rich-presence` table for `#Status_MainMenu` (`Browsing the main menu, level %level%`); every other game answers `null`.
- **Notes**: Source: `src/lib/discord-types.ts` (`DiscordPresenceApi`); live: `adapter/tauri-discord.ts`; mock: `adapter/mock-presence-text.ts`. The preview (`stores/discord.svelte.ts`, `presence`) reads it with the preview game and gives it to `previewModel`, which resolves a `#token` status with `resolveDisplay` (`discord-presence-text.ts`, the rules of `lapis-discord`'s `presence-text.md`; the case table is the vendored `scripts/tests/fixtures/discord/token-cases.json`, version 2, run by `scripts/tests/discord-presence-text.test.ts`). Only a table whose `format` is exactly `steam-rich-presence` is read. When there is no table, or the token stays unresolved, the `unresolved` setting applies. The texts are shown as plain text, never as HTML. The sample status of a Steam game is the token `#Status_MainMenu` (`discord-sample.ts`).

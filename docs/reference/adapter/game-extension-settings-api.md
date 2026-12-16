# GameExtensionSettingsApi

One extension's settings for one game: the keys the game sets itself. Any key a game leaves out inherits the extension's own config (`ExtensionConfigApi`). Source: `src/lib/extension-types.ts`; live: `adapter/tauri-discord.ts`; mock: `adapter/mock-game-settings.ts`. The only user so far is the Discord tab (`stores/discord.svelte.ts`, `components/discord/DiscordGameTab.svelte`, saved through `stores/game-edit.svelte.ts`).

## Discord presence

The bundled `lapis-discord` service (kind `Service`) keeps its defaults in its extension config and a game's overrides here. Every option is a key of `DiscordSettings` (`src/lib/discord-types.ts`; defaults in `discord-defaults.ts`, labels and explanations in `discord-options.ts`). The window reads a stored object with `parseDiscordSettings` / `parseDiscordOverrides` (`discord-parse.ts`), which drop unknown keys and bad values, and works out what the profile shows with `previewModel` (`discord-preview.ts`). The section appears in Settings only while the registry lists an enabled `lapis-discord`; Edit Game gets a Discord tab (shown only then) from `DiscordGameTab`, a controlled editor of the draft `EditDraft.discord` (`null` while unread or unavailable); the dialog saves it as the part `Discord settings` with its Save button, like every other tab. Game detail's Play menu launches with the run attribute `{ private: 'true' }`.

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

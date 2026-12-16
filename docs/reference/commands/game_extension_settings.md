# game_extension_settings commands

One extension's settings for one game (Edit Game > Discord), in `src-tauri/src/commands/game_extension_settings.rs`. `extension_id` is matched in any case.

### `game_extension_settings`

- **Since**: `0.4.0`
- **Params**: `game_id`: `Uuid`, `gameId`; `extension_id`: `String`, `extensionId`
- **Result**: the keys the game sets itself, as a JSON object; `{}` when it sets none
- **Errors**: `game.notFound`; `extension.notFound`; `extension.noGameSettings`
- **Events**: none
- **Example**: `gameExtensionSettings(gameId, extensionId)` -> `invoke('game_extension_settings', ...)`
- **Notes**: Any other key inherits the extension's own config.

### `set_game_extension_settings`

- **Since**: `0.4.0`
- **Params**: `game_id`: `Uuid`, `gameId`; `extension_id`: `String`, `extensionId`; `values`: JSON object, the whole set
- **Result**: the whole set after the call
- **Errors**: `game.notFound`; `extension.notFound`; `extension.noGameSettings`; `extension.invalidGameSettings` (`data.paths` lists the failing JSON pointers, such as `/line1/template`)
- **Events**: `gameExtensionSettingsChanged { gameId, extensionId }`, once, when something was written
- **Example**: `setGameExtensionSettings(gameId, extensionId, values)` -> `invoke('set_game_extension_settings', ...)`
- **Notes**: Replaces the whole set; `{}` makes every key inherit. Nothing is written when a check fails. Edit Game adds the failing field names to the part's message (`invalidSettingFields` in `discord-errors.ts`).

### `effective_game_extension_settings`

- **Since**: `0.4.0`
- **Params**: `game_id`: `Uuid`, `gameId`; `extension_id`: `String`, `extensionId`
- **Result**: the game's keys laid over the extension's own config, as a JSON object
- **Errors**: `game.notFound`; `extension.notFound`; `extension.noGameSettings`
- **Events**: none
- **Example**: `effectiveGameExtensionSettings(gameId, extensionId)` -> `invoke('effective_game_extension_settings', ...)`
- **Notes**: What the extension acts on, for a preview.

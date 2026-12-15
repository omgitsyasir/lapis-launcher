# providers commands

The key of the Steam metadata provider. The window can set it and ask whether it is set; nothing returns it.

### `steam_key_status`

- **Since**: `0.3.0`
- **Params**: none
- **Result**: `ProviderKeyStatus` (`src/lib/edit-types.ts`): `{ configured: boolean }`.
- **Errors**: `engine.notOpen` ("The engine did not open.") when there is no data folder.
- **Events**: none
- **Example**: `steamKeyStatus: () => invoke('steam_key_status')`
- **Notes**: Reads the provider config in the data dir; the key itself is never returned.

### `set_steam_key`

- **Since**: `0.3.0`
- **Params**: `key: String` (`key`), wrapped in a `SecretKey` so it is not logged
- **Result**: `ProviderKeyStatus` after saving.
- **Errors**: `engine.notOpen`; `providers.invalidKey` ("A Steam Web API key is 32 letters and digits (0-9, A-F)."); `providers.configUnreadable` (existing config could not be parsed, left untouched); `providers.writeFailed`.
- **Events**: none
- **Example**: `setSteamKey: (key) => invoke('set_steam_key', { key })`
- **Notes**: Writes the key into the provider's config file in the data dir (synchronous file I/O). Preserves other keys in that file.

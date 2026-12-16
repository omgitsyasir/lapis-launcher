# identity commands

The fake Steam identity (types: `Identity` in `src/lib/play-types.ts`). Since `0.4.0` the engine keeps it: its `StoreIdentity` for the platform `steam` is the only copy of the name and SteamID64 (`user_id` is `steamId64`, `display_name` is `accountName`). `StoreIdentity` has no language field, so the `language` is the engine's `host.language` (`host_language` / `set_host_language`), a BCP 47 tag. The window keeps speaking Steam names (`english`, `schinese`, ...): `src-tauri/src/steam_language.rs` maps each to a tag (`english` is `en`, `latam` `es-419`, `brazilian` `pt-BR`, `schinese` `zh-CN`, `tchinese` `zh-TW`, ...) and reads a tag back to the nearest Steam name (case-insensitive: exact first, then `zh-Hans*`/`zh-SG`, `zh-Hant*`/`zh-HK`/`zh-MO`, `es-<other>` as `latam`, `pt-<other>` as `portuguese`, `nb`/`nn` as `norwegian`, then the primary subtag); `english` when unset or unknown. `generated` is derived: a default the launcher made is stored with `display_name` empty and reads back as `accountName: "Player"`, `generated: true`; saving an identity stores the name, so it reads back `generated: false`.

**Migration (once):** the old `<data dir>/launcher/emulator-prefs.json` language moves into `host.language` when that is unset (the engine wins), and the file is deleted whatever it held, an unreadable or unknown one included; nothing writes it any more. A `<data dir>/launcher/identity.json` from an older launcher is read by the first `get_identity` (or emulator bind). Its name and id move into the engine only when the engine has no `steam` identity (the engine wins), its language moves into `host.language` when that is unset, and the file is deleted. A file that cannot be parsed or validated is renamed to `identity.json.bad` and never read again. Nothing writes `identity.json` any more.

### `get_identity`

- **Since**: `0.3.0`
- **Params**: none
- **Result**: `Identity` (`{ accountName, steamId64, language, generated }`)
- **Errors**: `internal` (engine data folder unknown), `identity.unreadable` (prefs or legacy file IO); plus `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke('get_identity')``
- **Notes**: Reads `store_identity("steam")`; when there is none (or its user id is not a personal-account SteamID64) a random one is made (`Player`, `english`, `generated: true`) and stored with `set_store_identity` so `{StoreUserId}` save paths resolve before anyone opens Settings. Runs the one-time `identity.json` migration first.

### `set_identity`

- **Since**: `0.3.0`
- **Params**: `identity`: `Identity`, `identity`
- **Result**: `Identity` as stored (trimmed, `generated: false`)
- **Errors**: `identity.invalid` with messages: name is 1 to 32 characters; name cannot contain `=`/control characters or start with `[`, `#`, `;`; not a Steam ID64 of a personal account; language not in the Steam language list; plus `internal`, `identity.unreadable`; plus `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke('set_identity', { identity })``
- **Notes**: Validates first, then `set_store_identity`; `set_host_language` (the BCP 47 tag of the chosen Steam language) runs only after the engine accepted the identity.

### `regenerate_steam_id`

- **Since**: `0.3.0`
- **Params**: none
- **Result**: `Identity` with a new random `steamId64`, other fields kept, `generated: false`
- **Errors**: `internal`, `identity.unreadable`; plus `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke('regenerate_steam_id')``
- **Notes**: Explicit player action. Same path as `set_identity`. Emulator bindings are rebuilt from the new identity at the next `launch_game`.

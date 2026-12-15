# identity commands

The fake Steam identity, kept in `<data dir>/launcher/identity.json` by the launcher and told to the engine (types: `Identity` in `src/lib/play-types.ts`).

### `get_identity`

- **Since**: `0.3.0`
- **Params**: none
- **Result**: `Identity` (`{ accountName, steamId64, language, generated }`)
- **Errors**: `internal` (engine data folder unknown), `identity.unreadable` (file IO or serialisation failure); plus `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke('get_identity')``
- **Notes**: Loads the identity file, or creates a random one (`Player`, `english`, `generated: true`) if missing or invalid; an invalid file is renamed to `identity.json.bad`. A newly created identity is sent to the engine with `set_store_identity` so `{StoreUserId}` save paths resolve. Writes are atomic (temp file then rename).

### `set_identity`

- **Since**: `0.3.0`
- **Params**: `identity`: `Identity`, `identity`
- **Result**: `Identity` as stored (trimmed, `generated: false`)
- **Errors**: `identity.invalid` with messages: name is 1 to 32 characters; name cannot contain `=`/control characters or start with `[`, `#`, `;`; not a Steam ID64 of a personal account; language not in the Steam language list; plus `internal`, `identity.unreadable`; plus `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke('set_identity', { identity })``
- **Notes**: Validates first, tells the engine, and saves to disk only after the engine accepted it.

### `regenerate_steam_id`

- **Since**: `0.3.0`
- **Params**: none
- **Result**: `Identity` with a new random `steamId64`, other fields kept, `generated: false`
- **Errors**: `internal`, `identity.unreadable`; plus `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke('regenerate_steam_id')``
- **Notes**: Explicit player action. Engine first, then disk, like `set_identity`. Emulator bindings are rebuilt from the new identity at the next `launch_game`.

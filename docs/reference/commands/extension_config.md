# extension_config commands

Each extension's settings: the `configSchema` its manifest declares and the config the player set (types: `ExtensionConfigDto` in `src/lib/extension-types.ts`). The engine checks values against the schema; `format: "secret"` fields are kept in the OS keychain (service `lapis-extension/<id>`, one account per JSON pointer, such as `/webApiKey`) and never returned. The rest of the config is the engine's `<data dir>/.lapis/extension-config.json`; nothing in the launcher writes under `<data dir>/extension-data/` (it only reads and removes an older launcher's Steam key file, see [engine](engine.md#legacy-steam-web-api-key)).

### `extension_config`

- **Since**: `0.4.0`
- **Params**: `id`: `String`, `id` (any case)
- **Result**: `ExtensionConfigDto`: `{ schema, value, secretsSet, secretStoreAvailable }`. `schema` is the manifest's `configSchema` (`null` when it declares none); `value` is the stored config with the schema's defaults filled in and secrets left out (`{}` when there is none); `secretsSet` lists the JSON pointers (`/webApiKey`, sorted) of the secrets that hold a value, never the values; `secretStoreAvailable` is `false` when the schema declares a secret and the keychain could not be read (then `secretsSet` is `[]`).
- **Errors**: `extension.notFound`; plus `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: `extensionConfig: (id) => invoke('extension_config', { id })`
- **Notes**: Read-only. An extension without a schema is not an error: `schema` is `null`, so the window shows no Settings for it.

### `set_extension_config`

- **Since**: `0.4.0`
- **Params**: `id`: `String`, `id`; `value`: `serde_json::Value`, `value` (the whole config)
- **Result**: `ExtensionConfigDto` as stored after the change (defaults filled in, secrets left out, `secretsSet` and `secretStoreAvailable` as above)
- **Errors**: `extension.notFound`; `extension.noConfig` (the manifest declares no schema); `extension.invalidConfig` (the message lists each failing JSON pointer, like `invalid config for extension 'x': /maxResults: must be at most 50; /webApiKey: must match the pattern`, at most 20 and then `and N more`; nothing is stored); `extension.secretStoreUnavailable` (a secret was set or cleared while the keychain is unusable; the whole call is rejected and nothing is stored); plus `EngineError` as above
- **Events**: `extensionConfigChanged` once on success
- **Example**: `setExtensionConfig: (id, value) => invoke('set_extension_config', { id, value })`
- **Notes**: Replaces the whole config, so a form must send the properties it cannot edit unchanged. For a secret member a string sets it, `null` clears it and an absent member leaves it untouched (a secret is not part of "the whole config"). The window maps each pointer's first segment to the field it belongs to (`src/lib/config-problems.ts`).

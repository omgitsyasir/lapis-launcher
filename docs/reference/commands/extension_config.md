# extension_config commands

Each extension's settings: the `configSchema` its manifest declares and the config the player set (types: `ExtensionConfigDto` in `src/lib/extension-types.ts`). The engine checks values against the schema and strips `format: "secret"` fields before storing; nothing in the launcher writes under `<data dir>/extension-data/`.

### `extension_config`

- **Since**: `0.4.0`
- **Params**: `id`: `String`, `id` (any case)
- **Result**: `ExtensionConfigDto`: `{ schema, value }`. `schema` is the manifest's `configSchema` (`null` when it declares none); `value` is the stored config with the schema's defaults filled in and secrets left out (`{}` when there is none).
- **Errors**: `extension.notFound`; plus `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: `extensionConfig: (id) => invoke('extension_config', { id })`
- **Notes**: Read-only. An extension without a schema is not an error: `schema` is `null`, so the window shows no Settings for it.

### `set_extension_config`

- **Since**: `0.4.0`
- **Params**: `id`: `String`, `id`; `value`: `serde_json::Value`, `value` (the whole config)
- **Result**: `ExtensionConfigDto` as stored after the change (defaults filled in, secrets left out)
- **Errors**: `extension.notFound`; `extension.noConfig` (the manifest declares no schema); `extension.invalidConfig` (the message lists each failing JSON pointer, like `invalid config for extension 'x': /maxResults: must be at most 50; /webApiKey: must match the pattern`, at most 20 and then `and N more`; nothing is stored); plus `EngineError` as above
- **Events**: `extensionConfigChanged` once on success
- **Example**: `setExtensionConfig: (id, value) => invoke('set_extension_config', { id, value })`
- **Notes**: Replaces the whole config, so a form must send the properties it cannot edit unchanged. Secrets are never persisted or written to the extension's `config.json`; they reach an extension through a setup call it answers itself (a later core). The window maps each pointer's first segment to the field it belongs to (`src/lib/config-problems.ts`).

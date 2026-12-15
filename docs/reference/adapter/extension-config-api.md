# ExtensionConfigApi

An extension's settings. Source: `src/lib/extension-types.ts`; live: `tauri.ts`; mock: `mock-extension-config.ts` (schemas in `src/lib/mock/extension-configs.ts`). The window turns a schema into a form with `src/lib/config-schema.ts` and maps engine errors to fields with `src/lib/config-problems.ts`; the store is `stores/extension-config.svelte.ts`.

### `extensionConfig`

- **Since**: `0.4.0`
- **Signature**: `extensionConfig(id: string): Promise<ExtensionConfigDto>`
- **Params**: `id`: an extension id, any case.
- **Result**: `{ schema: ConfigSchema | null, value }`: the manifest's `configSchema` (`null` without settings) and the stored config with defaults filled in and secrets left out.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: extension.notFound. Mock: the same.
- **Events**: None.
- **Live**: [`extension_config`](../commands/extension_config.md#extension_config) with `{ id }`
- **Mock**: Only `lapis-meta-steam` has a schema: `webApiKey` (string, secret, pattern `^[0-9A-Fa-f]{32}$`), `language` (enum `en`, `de`, `fr`; default `en`), `includeAdult` (boolean, default `false`) and `maxResults` (integer 1 to 50, default 20). Every other extension answers `schema: null`. The value is kept in memory.
- **Notes**: The Extensions view reads this for every card; a card shows a Settings button only when `schema` is not `null`.

### `setExtensionConfig`

- **Since**: `0.4.0`
- **Signature**: `setExtensionConfig(id: string, value: Record<string, unknown>): Promise<ExtensionConfigDto>`
- **Params**: `id`; `value`: the whole config (it replaces the stored one).
- **Result**: The stored config as `extensionConfig` returns it.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: extension.notFound, extension.noConfig, extension.invalidConfig (`invalid config for extension 'x': /a: reason; /b: reason`). Mock: the same codes and the engine's wording for `type`, `enum`, `minimum`, `maximum`, `minLength`, `maxLength`, `pattern` and `required`.
- **Events**: `extensionConfigChanged` after success (the mock emits it too).
- **Live**: [`set_extension_config`](../commands/extension_config.md#set_extension_config) with `{ id, value }`
- **Mock**: Checks the value like the engine (in schema order, at most 20 problems) and keeps it without its secrets. Differences from live: a `pattern` is a JavaScript expression, and one JavaScript cannot compile is not checked (the engine uses Rust regex syntax); only the schemas above exist.
- **Notes**: Secrets (`format: "secret"`) are never stored: the form never prefills them and leaves an empty one out of the value. The form also keeps the values of properties it cannot edit (arrays, objects) because the whole config is replaced.

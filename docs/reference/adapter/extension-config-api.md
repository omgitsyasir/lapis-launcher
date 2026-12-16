# ExtensionConfigApi

An extension's settings. Source: `src/lib/extension-types.ts`; live: `tauri.ts`; mock: `mock-extension-config.ts` (schemas in `src/lib/mock/extension-configs.ts`). The window turns a schema into a form with `src/lib/config-schema.ts` and maps engine errors to fields with `src/lib/config-problems.ts`; the store is `stores/extension-config.svelte.ts`.

### `extensionConfig`

- **Since**: `0.4.0`
- **Signature**: `extensionConfig(id: string): Promise<ExtensionConfigDto>`
- **Params**: `id`: an extension id, any case.
- **Result**: `{ schema: ConfigSchema | null, value, secretsSet: string[], secretStoreAvailable: boolean }`: the manifest's `configSchema` (`null` without settings), the stored config with defaults filled in and secrets left out, the JSON pointers of the secrets that hold a value (`/webApiKey`; values never leave the engine), and whether the system keychain can be used. An optional `problem: { code, message }` carries the extension's own standing problem (`lapis-discord` reports `discord.application-id-missing`, shown as "Discord app id not configured."); it is absent when there is none. The mock reports it for `lapis-discord` when the page is opened with `?discord=no-app-id`.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: extension.notFound. Mock: the same.
- **Events**: None.
- **Live**: [`extension_config`](../commands/extension_config.md#extension_config) with `{ id }`
- **Mock**: `lapis-discord` (bundled service) has a schema with one property per Discord option and no defaults (`src/lib/mock/discord-config.ts`; an empty config means every default). Otherwise only `lapis-meta-steam` has a schema: `webApiKey` (string, secret, pattern `^[0-9A-Fa-f]{32}$`), `language` (enum `en`, `de`, `fr`; default `en`), `includeAdult` (boolean, default `false`) and `maxResults` (integer 1 to 50, default 20). Every other extension answers `schema: null`, `secretsSet: []`, `secretStoreAvailable: true`. The value and the secrets are kept in memory (secrets apart, by extension id and pointer), and `createMockExtensionConfig` takes a host flag `secretStoreAvailable` (default `true`; the app's mock never turns it off, tests do): when `false`, a schema with a secret reports `secretStoreAvailable: false` and `secretsSet: []`, and a call that sets or clears a secret fails with `extension.secretStoreUnavailable` and changes nothing.
- **Notes**: The Extensions view reads this for every card; a card shows a Settings button only when `schema` is not `null`.

### `setExtensionConfig`

- **Since**: `0.4.0`
- **Signature**: `setExtensionConfig(id: string, value: Record<string, unknown>): Promise<ExtensionConfigDto>`
- **Params**: `id`; `value`: the whole config (it replaces the stored one). For a secret member a string sets it, `null` clears it and an absent member leaves it untouched.
- **Result**: The stored config as `extensionConfig` returns it.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: extension.notFound, extension.noConfig, extension.invalidConfig (`invalid config for extension 'x': /a: reason; /b: reason`), extension.secretStoreUnavailable (a secret was set or cleared while the keychain is unusable; nothing was stored). Mock: the same codes and the engine's wording for `type`, `enum`, `minimum`, `maximum`, `minLength`, `maxLength`, `pattern` and `required`.
- **Events**: `extensionConfigChanged` after success (the mock emits it too).
- **Live**: [`set_extension_config`](../commands/extension_config.md#set_extension_config) with `{ id, value }`
- **Mock**: Splits the secrets like the engine (string = set and validated with the rest, `null` = clear, absent = untouched), checks the value (in schema order, at most 20 problems) and keeps the rest. Secret values never appear in a result. Differences from live: a `pattern` is a JavaScript expression, and one JavaScript cannot compile is not checked (the engine uses Rust regex syntax); only the schemas above exist.
- **Notes**: Secrets (`format: "secret"`) are never shown: the form shows "Set" or "Not set" from `secretsSet`, sends a typed value as a string, an explicit Clear as `null`, and leaves an untouched or empty one out (`buildValue` in `config-schema.ts`). With `secretStoreAvailable: false` the secret input and Clear are disabled; an `extension.secretStoreUnavailable` error shows a form-level message and re-reads the config. The form also keeps the values of properties it cannot edit (arrays, objects) because the whole config is replaced.

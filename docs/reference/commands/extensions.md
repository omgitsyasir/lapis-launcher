# extensions commands

Listing, enabling and approving extensions, and trusted publishers (types: `src/lib/types.ts`, `extension-types.ts`).

### `list_extensions`

- **Since**: `0.3.0`
- **Params**: none
- **Result**: `ExtensionsOverview` (`{ extensions: InstalledExtension[], ... }`)
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke('list_extensions')``
- **Notes**: Read-only snapshot of installed extensions, load errors and trusted publishers.

### `extension_registry`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `RegistryDto` (`src/lib/registry-types.ts`): `acquisition`, `overlay`, `manifestSource`, `discover`, `saveSync`, `preset`, `metadata`, `companion` (each a list of `CapabilityDto { extensionId, version, folder, key, permissions, entryPoints }`) and `conflicts`
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none (re-read on `extensionsChanged`)
- **Example**: ``invoke('extension_registry')``
- **Notes**: What the enabled, approved extensions provide, bucketed by capability prefix (`metadata:steam` is in `metadata`). The window takes metadata providers, acquisition sources and emulator keys from here; no vendor is named in the app.

### `reload_extensions`

- **Since**: `0.3.0`
- **Params**: none
- **Result**: `void`
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `extensionsChanged` (expected after a rescan)
- **Example**: ``invoke('reload_extensions')``
- **Notes**: Asks the engine to rescan the extensions folder.

### `set_extension_enabled`

- **Since**: `0.3.0`
- **Params**: `id`: `String`, `id`; `enabled`: `bool`, `enabled`
- **Result**: `void`
- **Errors**: `extension.notUsable` when enabling an extension whose approval is not `approved`/`notRequired` (message is the extension's `problem`, else "Approve this version before enabling it."); plus `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `extensionsChanged`
- **Example**: ``invoke('set_extension_enabled', { id, enabled })``
- **Notes**: The approval check runs only when `enabled` is true, and an unknown id passes the launcher check and is left to the engine. Disabling is always allowed.

### `approve_extension`

- **Since**: `0.3.0`
- **Params**: `id`: `String`, `id`; `version`: `String`, `version`
- **Result**: `void`
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `extensionsChanged`
- **Example**: ``invoke('approve_extension', { id, version })``
- **Notes**: Records approval of that exact version. Does not enable it.

### `revoke_extension_approval`

- **Since**: `0.3.0`
- **Params**: `id`: `String`, `id`; `version`: `String`, `version`
- **Result**: `bool` (whether an approval existed)
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `extensionsChanged`
- **Example**: ``invoke('revoke_extension_approval', { id, version })``
- **Notes**: Returns false when there was nothing to revoke.

### `trust_publisher`

- **Since**: `0.3.0`
- **Params**: `key`: `String`, `key`; `name`: `String`, `name`
- **Result**: `void`
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `extensionsChanged` possible
- **Example**: ``invoke('trust_publisher', { key, name })``
- **Notes**: Adds a publisher key to the trusted list (`TrustedPublisher`).

### `untrust_publisher`

- **Since**: `0.3.0`
- **Params**: `key`: `String`, `key`
- **Result**: `bool` (whether the key was trusted)
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `extensionsChanged` possible
- **Example**: ``invoke('untrust_publisher', { key })``
- **Notes**: Removes a publisher from the trusted list.

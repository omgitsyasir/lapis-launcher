# extensions commands

Listing extensions and the registry, and the enable toggle (types: `src/lib/types.ts`, `extension-types.ts`).

### `list_extensions`

- **Since**: `0.3.0`
- **Params**: none
- **Result**: `ExtensionsOverview` (`{ extensions: InstalledExtension[], ... }`)
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke('list_extensions')``
- **Notes**: Read-only snapshot of installed extensions and load errors.

### `extension_registry`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `RegistryDto` (`src/lib/registry-types.ts`): `acquisition`, `overlay`, `manifestSource`, `discover`, `saveSync`, `preset`, `metadata`, `companion` (each a list of `CapabilityDto { extensionId, version, folder, key, permissions, entryPoints }`; overlay entries only also `role`, `emulates`, `prepare` and `prepareOptional`, since core v0.1.0-beta.8) and `conflicts`
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none (re-read on `extensionsChanged`)
- **Example**: ``invoke('extension_registry')``
- **Notes**: What the enabled extensions provide, bucketed by capability prefix (`metadata:steam` is in `metadata`). The window takes metadata providers, acquisition sources and emulator keys from here; no vendor is named in the app.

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
- **Errors**: `extension.notUsable` when enabling an extension that has a `problem` (message is the `problem`); plus `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `extensionsChanged`
- **Example**: ``invoke('set_extension_enabled', { id, enabled })``
- **Notes**: The problem check runs only when `enabled` is true, and an unknown id passes the launcher check and is left to the engine. Disabling is always allowed.

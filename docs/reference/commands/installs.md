# installs commands

Installing and updating extensions. Nothing here enables (types: `src/lib/extension-types.ts`).

### `install_extension`

- **Since**: `0.3.0`
- **Params**: `source`: `InstallSourceDto`, `source` (`{ repo, tag?, tagPrefix? }`)
- **Result**: `InstalledExtension` (`src/lib/types.ts`)
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `extensionsChanged` expected
- **Example**: ``invoke('install_extension', { source })``
- **Notes**: Downloads a GitHub release. `repo`, `tag` and `tagPrefix` are trimmed (blank means none); asset pattern and GitHub token are never set. Network IO inside the engine; engine codes: TODO.

### `install_extension_file`

- **Since**: `0.3.0`
- **Params**: `path`: `String`, `path`
- **Result**: `InstalledExtension` (`src/lib/types.ts`)
- **Errors**: `extension.badArchive` ("Choose a .zip file to install." for blank, "That is not a .zip file." for a non-`.zip` extension); plus `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `extensionsChanged` expected
- **Example**: ``invoke('install_extension_file', { path })``
- **Notes**: The path is trimmed and must end in `.zip` (case-insensitive). The adapter's `pickExtensionZip` supplies it from a file dialog.

### `install_extension_folder`

- **Since**: `0.4.0`
- **Params**: `path`: `String`, `path`
- **Result**: `InstalledExtension` (`src/lib/types.ts`), with `source: "folder"`
- **Errors**: `extension.invalidManifest` ("Choose a folder to install." for a blank path); plus `EngineError` (`{code, message, notices?}`, structured, not a plain String), such as `extension.invalidManifest` or `extension.integrity` from the package itself; `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `extensionsChanged` expected
- **Example**: ``invoke('install_extension_folder', { path })``
- **Notes**: The path is trimmed; the engine checks the folder. Installing never enables. The adapter's `pickExtensionFolder` supplies the path from a folder dialog.

### `uninstall_extension`

- **Since**: `0.4.0`
- **Params**: `id`: `String`, `id`
- **Result**: `()`
- **Errors**: `extension.bundled` (official extensions can be turned off, not removed), `extension.inUse` (an overlay or companion while a game uses it), `extension.notFound`; plus `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `extensionsChanged` expected
- **Example**: ``invoke('uninstall_extension', { id })``
- **Notes**: Removes an extension that was added (GitHub, file or folder).

### `check_extension_updates`

- **Since**: `0.3.0`
- **Params**: none
- **Result**: `Vec<ExtensionUpdate>` (`extension-types.ts`)
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke('check_extension_updates')``
- **Notes**: Uses `UpdateOptions::default()`. Read-only network check.

### `update_extension`

- **Since**: `0.3.0`
- **Params**: `id`: `String`, `id`
- **Result**: `Option<InstalledExtension>`; `null` when already current
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `extensionsChanged` when updated
- **Example**: ``invoke('update_extension', { id })``
- **Notes**: Uses `UpdateOptions::default()`. The update keeps the extension's `enabled` flag.

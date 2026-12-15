# ExtensionInstallApi

Installing and updating extensions. Source: `src/lib/extension-types.ts`; live: `tauri.ts`; mock: `mock-installs.ts`. Mock network calls wait 800 ms. Nothing installed is enabled.

### `installExtension`

- **Since**: `0.3.0`
- **Signature**: `installExtension(source: InstallSource): Promise<InstalledExtension>`
- **Params**: `source`: `{repo, tagPrefix?}`, a GitHub release source.
- **Result**: The installed extension (disabled).
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: extension.releaseNotFound, extension.rateLimited, extension.sourceConflict, extension.integrity, extension.wrongPlatform, extension.tooLarge. Mock: a `repo` starting `fail/` gives `extension.releaseNotFound`, `limit/` gives `extension.rateLimited`; `extension.sourceConflict` if the id came from another source.
- **Events**: Mock: `extensionsChanged`.
- **Live**: [`install_extension`](../commands/installs.md#install_extension) with `{ source }`
- **Mock**: The id is `tagPrefix` (trailing `-` trimmed) or the repo name, `source: 'github'`, version `1.0.0`. The result is disabled with no `problem`; `setExtensionEnabled(id, true)` enables it. A replaced extension keeps its `enabled`.
- **Notes**: The Extensions view asks once before turning a fresh install on (Enable / Not now).

### `installExtensionFile`

- **Since**: `0.3.0`
- **Signature**: `installExtensionFile(path: string): Promise<InstalledExtension>`
- **Params**: `path`: a `.zip`.
- **Result**: The installed extension (disabled).
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Mock: never rejects.
- **Events**: Mock: `extensionsChanged`.
- **Live**: [`install_extension_file`](../commands/installs.md#install_extension_file) with `{ path }`
- **Mock**: `source: 'file'`; the id is the file name without `.zip`, slugged; no file is read.
- **Notes**: The mock P2P uses this to install a received extension.

### `installExtensionFolder`

- **Since**: `0.4.0`
- **Signature**: `installExtensionFolder(path: string): Promise<InstalledExtension>`
- **Params**: `path`: an unpacked extension folder.
- **Result**: The installed extension (disabled, `source: 'folder'`).
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Mock: a path ending `fail` gives `extension.invalidManifest`.
- **Events**: Mock: `extensionsChanged`.
- **Live**: [`install_extension_folder`](../commands/installs.md#install_extension_folder) with `{ path }`
- **Mock**: The id is the folder name, slugged; nothing is read.
- **Notes**: None.

### `uninstallExtension`

- **Since**: `0.4.0`
- **Signature**: `uninstallExtension(id: string): Promise<void>`
- **Params**: `id`.
- **Result**: Nothing; the extension is gone.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: `extension.bundled`, `extension.inUse`, `extension.notFound`. Mock: the same three; `extension.inUse` for an overlay or companion while any mock game is running.
- **Events**: Mock: `extensionsChanged`.
- **Live**: [`uninstall_extension`](../commands/installs.md#uninstall_extension) with `{ id }`
- **Mock**: Removes the entry from the in-memory overview.
- **Notes**: Only extensions with `source !== 'bundled'` can be uninstalled.

### `checkExtensionUpdates`

- **Since**: `0.3.0`
- **Signature**: `checkExtensionUpdates(): Promise<ExtensionUpdate[]>`
- **Params**: none
- **Result**: One entry per GitHub-sourced extension.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None.
- **Live**: [`check_extension_updates`](../commands/installs.md#check_extension_updates) with no args
- **Mock**: Only the first GitHub-sourced extension reports an update, until `updateExtension` ran for it.
- **Notes**: Per-extension failures arrive inside entries (`error`), not as a rejection.

### `updateExtension`

- **Since**: `0.3.0`
- **Signature**: `updateExtension(id: string): Promise<InstalledExtension | null>`
- **Params**: `id`.
- **Result**: The updated extension, or `null` when there is no newer release.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: extension.notFromRelease. Mock: `extension.notFound`; `extension.notFromRelease` unless `source` is `github`.
- **Events**: Mock: `extensionsChanged`.
- **Live**: [`update_extension`](../commands/installs.md#update_extension) with `{ id }`
- **Mock**: The first call bumps the minor version and keeps `enabled`; later calls return `null`.
- **Notes**: None.

### `pickExtensionZip`

- **Since**: `0.3.0`
- **Signature**: `pickExtensionZip(): Promise<string | null>`
- **Params**: none
- **Result**: The `.zip` picked, or `null` if cancelled.
- **Errors**: Never rejects.
- **Events**: None.
- **Live**: No command, client-side: `open()` filtered to `zip`.
- **Mock**: Always `C:\Downloads\lapis-extension-windows.zip`.
- **Notes**: None.

### `pickExtensionFolder`

- **Since**: `0.4.0`
- **Signature**: `pickExtensionFolder(): Promise<string | null>`
- **Params**: none
- **Result**: The folder picked, or `null` if cancelled.
- **Errors**: Never rejects.
- **Events**: None.
- **Live**: No command, client-side: `open({ directory: true })`.
- **Mock**: Always `C:\Projects\my-extension`.
- **Notes**: None.

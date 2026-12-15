# ExtensionInstallApi

Installing and updating extensions. Source: `src/lib/extension-types.ts`; live: `tauri.ts`; mock: `mock-installs.ts`. Mock network calls wait 800 ms. Nothing installed is trusted, approved or enabled.

### `installExtension`

- **Since**: `0.3.0`
- **Signature**: `installExtension(source: InstallSource): Promise<InstalledExtension>`
- **Params**: `source`: `{repo, tagPrefix?}`, a GitHub release source.
- **Result**: The installed extension (disabled).
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: extension.releaseNotFound, extension.rateLimited, extension.sourceConflict. Mock: a `repo` starting `fail/` gives `extension.releaseNotFound`, `limit/` gives `extension.rateLimited`; `extension.sourceConflict` if the id came from another source.
- **Events**: Mock: `extensionsChanged`.
- **Live**: [`install_extension`](../commands/installs.md#install_extension) with `{ source }`
- **Mock**: Known repos resolve through `OFFICIAL_CATALOG` with the official key; others get a made-up key and version `1.0.0`. Result is `refused` (untrusted) or `needed` (trusted publisher).
- **Notes**: None.

### `installExtensionFile`

- **Since**: `0.3.0`
- **Signature**: `installExtensionFile(path: string): Promise<InstalledExtension>`
- **Params**: `path`: a `.zip`.
- **Result**: The installed extension (disabled).
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Mock: never rejects.
- **Events**: Mock: `extensionsChanged`.
- **Live**: [`install_extension_file`](../commands/installs.md#install_extension_file) with `{ path }`
- **Mock**: Id is `file-<n>-<name>`; no file is read.
- **Notes**: The mock P2P uses this to install a received extension.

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
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: extension.notFromRelease. Mock: `extension.notFound`; `extension.notFromRelease` for folder installs.
- **Events**: Mock: `extensionsChanged`.
- **Live**: [`update_extension`](../commands/installs.md#update_extension) with `{ id }`
- **Mock**: The first call bumps the minor version, disables it and sets approval `changed` or `refused`; later calls return `null`.
- **Notes**: None.

### `publisherFingerprint`

- **Since**: `0.3.0`
- **Signature**: `publisherFingerprint(key: string): Promise<string | null>`
- **Params**: `key`: base64 key.
- **Result**: A grouped hex fingerprint, or `null` for a key that is not a base64 ed25519 public key.
- **Errors**: A bad key resolves `null` rather than rejecting.
- **Events**: None.
- **Live**: [`publisher_fingerprint`](../commands/installs.md#publisher_fingerprint) with `{ key }`
- **Mock**: A deterministic hash shown as 8 groups of 4 hex digits; not a real digest.
- **Notes**: The mock accepts any base64 string; the engine requires a real ed25519 key.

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

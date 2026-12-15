# updates commands

Version info and the manual update check and install. Nothing runs unless the window calls it: there is no startup or background check. TS types in `src/lib/update-types.ts`. Errors are `EngineError { code, message }`.

### `app_info`

- **Since**: `0.3.0`
- **Params**: none (takes the `AppHandle`)
- **Result**: `AppInfo` `{ version, updaterEnabled, updaterNote }`; `updaterNote` is the reason updates are off, else `null`.
- **Errors**: none in practice.
- **Events**: none
- **Example**: `appInfo: () => invoke('app_info')`
- **Notes**: Derived from the package version and the `updater` plugin config.

### `check_update`

- **Since**: `0.3.0`
- **Params**: none
- **Result**: `UpdateInfo | null`: `{ version, currentVersion, date (RFC 3339 or null), notes }`; `null` when already current.
- **Errors**: `update.notConfigured` (updater disabled in this build; message is the config reason); `update.noRelease` ("No published release yet. Check back after the next release.") for a 404, "not found" or "could not fetch a valid release json"; `update.checkFailed` ("The update check failed: ...") otherwise.
- **Events**: none
- **Example**: `checkUpdate: () => invoke('check_update')`
- **Notes**: Network call to the updater endpoint.

### `install_update`

- **Since**: `0.3.0`
- **Params**: `version: String` (`version`), the version returned by `check_update`
- **Result**: `void`; on success the app restarts and the call never returns.
- **Errors**: `update.notConfigured`; `update.noRelease` / `update.checkFailed` (from the re-check); `update.changed` ("The available version changed. Check for updates again.") if the re-check finds a different version or none; `update.installFailed` ("The update could not be installed: ...").
- **Events**: none
- **Example**: `installUpdate: (version) => invoke('install_update', { version })`
- **Notes**: Re-checks, then downloads and installs, then calls `app.restart()`. Progress callbacks are not forwarded to the window.

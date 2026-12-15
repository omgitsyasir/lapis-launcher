# UpdateApi

Launcher self-update. Source: `src/lib/update-types.ts`; live: `tauri.ts`; mock: `mock-updates.ts`.

### `appInfo`

- **Since**: `0.3.0`
- **Signature**: `appInfo(): Promise<AppInfo>`
- **Params**: none
- **Result**: `AppInfo` (`version`, `updaterEnabled`, `updaterNote`).
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None.
- **Live**: [`app_info`](../commands/updates.md#app_info) with no args
- **Mock**: Fixed `0.1.0` with the updater disabled.
- **Notes**: None.

### `checkUpdate`

- **Since**: `0.3.0`
- **Signature**: `checkUpdate(): Promise<UpdateInfo | null>`
- **Params**: none
- **Result**: `UpdateInfo`, or `null` when this is the latest.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Mock: always `update.notConfigured`.
- **Events**: None.
- **Live**: [`check_update`](../commands/updates.md#check_update) with no args
- **Mock**: Always rejects.
- **Notes**: Only runs when asked.

### `installUpdate`

- **Since**: `0.3.0`
- **Signature**: `installUpdate(version: string): Promise<void>`
- **Params**: `version`.
- **Result**: Resolves when installed.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Mock: always `update.notConfigured`.
- **Events**: None.
- **Live**: [`install_update`](../commands/updates.md#install_update) with `{ version }`
- **Mock**: Always rejects.
- **Notes**: None.

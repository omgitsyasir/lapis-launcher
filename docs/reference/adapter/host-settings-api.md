# HostSettingsApi

A small key/value store the launcher keeps in step across a user's devices. Source: `src/lib/host-settings-types.ts`; live: `adapter/tauri.ts`; mock: `adapter/mock-host-settings.ts`. The only user so far is Appearance's "Match my other devices" toggle (`theme/theme.svelte.ts`, `theme/host-sync.ts`), which keeps one key per appearance field under `appearance.`: `scheme`, `darkPreset`, `lightPreset`, `accentOverride`, `adaptArtwork`, `roundness`, `uiScale`, `fontUi`, `fontHeading`. A device's own switch is not synced.

The live adapter refuses both methods with `lapis.needsCore` until core offers a synced store for host settings. The toggle then stays off and the row shows a muted "Needs sync" note.

### `hostSettings`

- **Since**: `0.4.0`
- **Signature**: `hostSettings(): Promise<Record<string, unknown>>`
- **Params**: None.
- **Result**: Every stored key with its value; `{}` when nothing is stored.
- **Errors**: Live: `lapis.needsCore` ("Needs Lapis core beta.10 or newer.").
- **Events**: None.
- **Live**: No command yet; rejects with `lapis.needsCore`.
- **Mock**: An in-memory map that resets on reload; returns a copy.
- **Notes**: Turning "Match my other devices" on reads this first: stored appearance keys are adopted, and an empty store is filled from this device.

### `setHostSettings`

- **Since**: `0.4.0`
- **Signature**: `setHostSettings(changes: Record<string, unknown | null>): Promise<Record<string, unknown>>`
- **Params**: `changes`: each key to set; a `null` value removes the key.
- **Result**: The whole store after the change.
- **Errors**: Live: `lapis.needsCore`. Mock: `hostSettings.invalid` when `changes` is not an object.
- **Events**: None.
- **Live**: No command yet; rejects with `lapis.needsCore`.
- **Mock**: Applies the changes to the in-memory map and returns a copy of it.
- **Notes**: While the toggle is on, every appearance change is written through this method.

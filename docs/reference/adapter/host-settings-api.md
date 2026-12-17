# HostSettingsApi

A small key/value store the launcher keeps in step across a user's devices. Source: `src/lib/host-settings-types.ts`; live: `adapter/tauri.ts` (commands in `commands/host_settings.rs`); mock: `adapter/mock-host-settings.ts`. Users: Appearance's "Match my other devices" toggle (`theme/theme.svelte.ts`, `theme/host-sync.ts`), which keeps one key per appearance field under `appearance.`: `scheme`, `darkPreset`, `lightPreset`, `accentOverride`, `adaptArtwork`, `roundness`, `uiScale`, `fontUi`, `fontHeading`. A device's own switch is not synced. The welcome wizard keeps `identity.recoveryKitMadeAt` (an ISO date, when the user made a recovery kit) under the `identity.` key; `stores/user-identity.svelte.ts` reads it on load and writes it after a kit is made.

The host id is fixed in Rust (`lapis-launcher`), never sent by the window. The theme store re-reads the settings on `hostSettingsChanged` while the toggle is on. A refused call turns the toggle off with a muted note ("Needs sync", "Too much to sync" for `settings.tooLarge`, "Could not sync").

### `hostSettings`

- **Since**: `0.4.0`
- **Signature**: `hostSettings(): Promise<Record<string, unknown>>`
- **Params**: None.
- **Result**: Every stored key with its value; `{}` when nothing is stored.
- **Errors**: None in practice.
- **Events**: None.
- **Live**: [`host_settings`](../commands/host_settings.md#host_settings)
- **Mock**: An in-memory map that resets on reload; returns a copy.
- **Notes**: Turning "Match my other devices" on reads this first: stored appearance keys are adopted, and an empty store is filled from this device.

### `setHostSettings`

- **Since**: `0.4.0`
- **Signature**: `setHostSettings(changes: Record<string, unknown | null>): Promise<Record<string, unknown>>`
- **Params**: `changes`: each key to set; a `null` value removes the key.
- **Result**: The whole store after the change.
- **Errors**: `settings.invalid`; `settings.tooLarge` (more than 256 keys, or a value over 16 KiB; `data.paths`). Mock: `hostSettings.invalid` when `changes` is not an object; the same `settings.tooLarge`.
- **Events**: `hostSettingsChanged`.
- **Live**: [`set_host_settings`](../commands/host_settings.md#set_host_settings) with `{ changes }`; a `null` removes the key.
- **Mock**: Applies the changes to the in-memory map (a `null` removes the key) and returns a copy of it.
- **Notes**: While the toggle is on, every appearance change is written through this method.

## Keys the launcher writes

- `friends.toastsInGame` (bool, default on): whether core sends friend notices (a friend coming online, a request) to the running game's HUD. The launcher writes it from Settings > Identity > Notifications, core reads it, and the HUD has no setting of its own. Only an exact `false` turns it off (`friend-settings.ts`).

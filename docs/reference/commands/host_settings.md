# host_settings commands

Settings the launcher keeps in step across a user's devices, as core's synced host settings (`src-tauri/src/commands/host_settings.rs`). The host id is the constant `HOST_ID = "lapis-launcher"` in Rust: it is never a parameter, so the window cannot read or write another host's settings. The user is Appearance's "Match my other devices" (`theme/theme.svelte.ts`).

### `host_settings`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: the stored settings as a JSON object; `{}` initially
- **Errors**: none in practice (`settings.invalid` if the host id were bad)
- **Events**: none
- **Example**: `hostSettings()` -> `invoke('host_settings')`
- **Notes**: Which keys sync stays with the launcher; core never reads them.

### `set_host_settings`

- **Since**: `0.4.0`
- **Params**: `changes`: JSON object, key to value; a JSON `null` removes the key (core's `Option::None`)
- **Result**: the stored settings after the call
- **Errors**: `settings.invalid` (an empty, over-long or control-character key; `data.paths` names it); `settings.tooLarge` (more than 256 keys: `["/"]`; a value over 16 KiB: `["/<key>"]`)
- **Events**: `hostSettingsChanged { host }` when something changed
- **Example**: `setHostSettings(changes)` -> `invoke('set_host_settings', { changes })`
- **Notes**: Nothing is written when a check fails. A value cannot itself be `null`.

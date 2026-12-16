# discord_status commands

The live status of the bundled `lapis-discord` service for Settings > Discord (`src-tauri/src/commands/discord_status.rs`). The generic `extension_call` is not a command: this one only ever calls `status` of `lapis-discord`, with no parameters, so the window cannot reach another method or extension through it.

### `discord_status`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `{ discord, showing, problem?, extension }`. `discord` is `connected` or `disconnected` (Discord's desktop app is reachable or not); `showing` is whether a presence is on the profile now; `problem` is `{ code, message }` when the extension reports a standing problem (`discord.application-id-missing`, or a missing `library` permission), omitted otherwise; `extension` is `running`, `notRunning` or `notInstalled`. The extension answers the first three members; `extension` is added here.
- **Errors**: a missing, disabled, stopped or unresponsive extension is not an error: the result is `discord: "disconnected"`, `showing: false` and `extension: "notInstalled"` (`extension.notFound`) or `"notRunning"` (`extension.disabled`, `extension.notUsable`, `extension.notRunning`, `extension.callTimeout`). Any other failure (`extension.callFailed`, `extension.protocolMismatch`) is returned as the engine's `EngineError`; the engine's startup error if it did not open.
- **Problem codes** (the window reads them exactly; `src/lib/discord-status.ts`, `problemView`): `discord.library-missing` means an older `lapis-discord` is installed (permissions come from the manifest and are approved at install), and offers Update the Discord extension, which opens Extensions to update or reinstall it; `discord.invalid-setting` shows the message only (a build issue); `discord.application-id-missing` offers Choose a game (the id is set in Edit > Discord > Advanced); any other code shows the message only. A failed call to Discord (IPC) is `discord: "disconnected"`, shown as "Discord not running", never a problem.
- **Events**: none. The extension's own notification `statusChanged` (same shape, without `extension`) arrives as `engine-event.extensionNotification`.
- **Example**: `discordStatus: () => invoke('discord_status')`
- **Notes**: The answer is read defensively: a missing or wrongly typed member reads as `disconnected` and hidden. The pure mapping (`parse_status`, `status_from`) has Rust tests.

# p2p_connection commands

How this launcher reaches other devices through the `lapis-p2p` daemon: STUN, IPv6, "help my devices connect" and custom servers. Settings live in `<data_dir>/launcher/p2p-connection.json` (per launcher, never synced). All take `State<P2pState>`; a missing host yields `p2p.daemon-unavailable`. TS types are in `src/lib/connection-types.ts`. Errors are `EngineError { code, message }`: `p2p.connection-invalid`, `p2p.daemon-unavailable`, `p2p.rpc-error`. No command takes a role, an override name or a config path: those are constants in `src-tauri/src/p2p/connection_edit.rs`.

### `p2p_connection_settings`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `{ settings: ConnectionSettings, defaults: ConnectionSettings }`. A missing, unreadable or invalid file gives the defaults; an explicitly stored empty `stunServers` stays empty.
- **Errors**: `p2p.daemon-unavailable` if there is no host.
- **Events**: none
- **Example**: `p2pConnectionSettings: () => invoke('p2p_connection_settings')`
- **Notes**: Reads the file; works while the daemon is stopped. The defaults are three STUN servers (Cloudflare, Google, Twilio), IPv6 on, both helping toggles off, a relay cap of 1 000 000 bytes per second and no custom servers.

### `p2p_connection_set_settings`

- **Since**: `0.4.0`
- **Params**: `settings: ConnectionSettings` (`settings`)
- **Result**: `{ settings, restartNeeded }`: the cleaned settings that were saved.
- **Errors**: `p2p.connection-invalid` (the message quotes the entry and says what is wrong; nothing is saved); `p2p.rpc-error` if the file cannot be saved or the daemon refuses an edit (the message names the config path); `p2p.daemon-unavailable`.
- **Events**: `connectionChanged`
- **Example**: `p2pConnectionSetSettings: (settings) => invoke('p2p_connection_set_settings', { settings })`
- **Notes**: Trims, drops blanks, de-duplicates case-insensitively and limits each list to 8 entries of at most 300 characters. A STUN entry is `host:port`; a discovery entry is `https://host[:port]/...?id=<DeviceID>`; a relay is `relay://host:port/?id=<DeviceID>[&token=...]` or `dynamic+https://host[/path]`; the relay cap is 0 (unlimited) or 1 to 1 000 000 000. Syncthing's public servers (`syncthing.net` and subdomains) are refused. A `token=` value never appears in a message. While the daemon runs the live keys and the friend grants apply at once and the start-time keys are written for the next start (`restartNeeded` says they differ from what runs); while it is stopped the call only saves and `restartNeeded` is `false`.

### `p2p_connection_status`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `ConnectionStatus` (see [connection-api.md](../adapter/connection-api.md)).
- **Errors**: `p2p.daemon-unavailable` if there is no host. A stopped or unresponsive daemon is `running: false`, never an error.
- **Events**: none
- **Example**: `p2pConnectionStatus: () => invoke('p2p_connection_status')`
- **Notes**: One `v1.status` read (10 s limit) mapped to the DTO; every field the daemon omits maps to an empty value and unknown fields are ignored.

### `p2p_connection_restart`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `void`
- **Errors**: `p2p.daemon-unavailable` if there is no host.
- **Events**: `statusChanged` (the daemon stops, then starts)
- **Example**: `p2pConnectionRestart: () => invoke('p2p_connection_restart')`
- **Notes**: Asks the supervisor to stop the daemon in order and start it again, so STUN, IPv6 and custom servers take effect. Does nothing when the daemon should not run. It returns at once, not when the daemon is back.

# ConnectionApi

Reachability settings for the peer-to-peer daemon. Source: `src/lib/connection-types.ts`; live: `tauri-connection.ts`; mock: `mock-connection.ts` (stub in this release; plan 02b makes it realistic). The `connectionChanged` event arrives on the P2P stream (`subscribeP2p`).

`ConnectionSettings` is `{ stunServers, ipv6, helpDevices, helpFriends, relayMaxBytesPerSec, discoveryServers, relays }`. `ConnectionStatus` is `{ running, listen, externalAddresses, natMappings, relay, globalDiscovery, lanDiscovery, ipv6: { setting, state: 'off' | 'listening' | 'unavailable', reason: 'no-address' | 'bind-failed' | 'daemon-refused' | null, address }, listenErrors, restartNeeded, helping: { devices, friends } }`.

### `p2pConnectionSettings`

- **Since**: `0.4.0`
- **Signature**: `p2pConnectionSettings(): Promise<ConnectionSettingsView>`
- **Params**: none
- **Result**: The saved settings and the defaults.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: p2p.daemon-unavailable.
- **Events**: None.
- **Live**: [`p2p_connection_settings`](../commands/p2p_connection.md#p2p_connection_settings) with no args
- **Mock**: Stub in this release: kept in memory, starting at the defaults.
- **Notes**: None.

### `p2pConnectionSetSettings`

- **Since**: `0.4.0`
- **Signature**: `p2pConnectionSetSettings(settings: ConnectionSettings): Promise<ConnectionSaveResult>`
- **Params**: `settings`.
- **Result**: The cleaned settings and whether a restart is needed for them to apply.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: p2p.connection-invalid, p2p.rpc-error, p2p.daemon-unavailable. Mock: none.
- **Events**: P2P `connectionChanged` (live).
- **Live**: [`p2p_connection_set_settings`](../commands/p2p_connection.md#p2p_connection_set_settings) with `{ settings }`
- **Mock**: Stub in this release: keeps the value, never validates, `restartNeeded` is `false`.
- **Notes**: None.

### `p2pConnectionStatus`

- **Since**: `0.4.0`
- **Signature**: `p2pConnectionStatus(): Promise<ConnectionStatus>`
- **Params**: none
- **Result**: What the daemon reports about listeners, NAT mappings, relay and discovery, plus IPv6 and restart state.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: p2p.daemon-unavailable (no host only).
- **Events**: None.
- **Live**: [`p2p_connection_status`](../commands/p2p_connection.md#p2p_connection_status) with no args
- **Mock**: Stub in this release: always `running: false` with empty lists.
- **Notes**: Not reported by the daemon (v0.1.0), so never shown: the NAT type, per-method NAT errors, whether a STUN server answered, and relay load. `listenErrors` is always `[]` on v0.1.0 and fills in with the v0.2.0 pin.

### `p2pConnectionRestart`

- **Since**: `0.4.0`
- **Signature**: `p2pConnectionRestart(): Promise<void>`
- **Params**: none
- **Result**: Resolves when the restart was requested.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: p2p.daemon-unavailable.
- **Events**: P2P `statusChanged` (live).
- **Live**: [`p2p_connection_restart`](../commands/p2p_connection.md#p2p_connection_restart) with no args
- **Mock**: Stub in this release: resolves and does nothing.
- **Notes**: None.

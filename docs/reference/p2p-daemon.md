# p2p daemon

What the launcher asserts about the supervised lapis-p2p daemon and what it publishes to the
lapis-p2p extension's sidecar. Level-2 headings only (docs-check parses level-3 backticked names).

## Daemon config

Applied with `v1.config.set` on every start (`src-tauri/src/p2p/baseline.rs`), then the caller's extras:

- `device.name`: the user's chosen name (first run: the OS host name).
- `mesh.enabled`, `proxy.enabled`, `control.http.enabled`: all `false`.
- `transfer.directory`: the sync inbox `<data_dir>/launcher/p2p/inbox` (since `0.4.0`). It is created
  (`create_dir_all`) before the config calls are sent.

Trust settings (roles, auto-accept, relay, discovery) are never touched.

Upgrading: older installs had `transfer.directory` at
`<data_dir>/extension-data/lapis-p2p/p2p/lapis/inbox`. Because the value is set on every start, the
daemon is moved to the sync inbox on the first start of the new launcher. Nothing in the old folder is
deleted or moved. Friend cards do not depend on it (see below). "Forget this device" removes the sync
inbox as well as the daemon home; a missing folder is not an error.

## daemon.json

`<data_dir>/extension-data/lapis-p2p/daemon.json`, written atomically when the daemon is ready and
removed when it is gone. Read by the extension's sidecar (not by the launcher). Version `v: 1`; fields:

- `v`: `1`
- `controlAddress`: where the daemon's control socket is
- `deviceId`, `version`, `pid`, `startedAt` (RFC 3339, UTC)
- `transferDirectory`: absolute path of the sync inbox (since `0.4.0`; additive, `v` is unchanged)

## Sync inbox

The sidecar scans `transferDirectory` for `lapis-sync-*` files that own devices send to each other. The
launcher never lists, moves, installs or rejects them:

- `incoming.rs` `on_offered` returns early when `inbox::is_own_sync_traffic(name, role)` holds: the
  offer name starts with `lapis-sync-` (case-sensitive) AND the sender's `v1.peers.list` role is `full`
  or `admin` (both are device-group members). The launcher never grants either to friends. No reject, list entry, `incomingChanged` event,
  persistence or folder is produced.
- A `lapis-sync-*` offer from any other peer (e.g. `restricted`) is auto-rejected like any non-card name.
- Approving sync offers is the sidecar's job; the prefix is a stopgap until the daemon has a transfer
  tag or app channel.
- Friend game and extension cards still land in
  `extension-data/lapis-p2p/p2p/lapis/inbox/<offerId>`: accept approves each card with that explicit
  `directory`, so they do not use `transfer.directory`.
- Outgoing lists come only from the launcher's own share records, so sidecar sends never appear there.

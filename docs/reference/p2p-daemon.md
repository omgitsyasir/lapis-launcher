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

## Process lifetime

Dropping the guard (or the launcher exiting) kills the daemon's whole process tree, grandchildren included: on Windows through a kill-on-close job the process joins before it runs (it is created suspended, then resumed), on Unix by killing its process group (`src-tauri/src/p2p/process.rs`).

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

## Roles and sync membership

The sync group is "the peers of this daemon with role `full` or `admin`" (the `lapis-p2p-sync` Remote reads them from `v1.peers.list`). So a role is a share of the user's saves, achievements, playtime and library, and the launcher hands it out with care:

- Only the "Add my device" flow grants `full`. `src-tauri/src/p2p/device_pairing.rs` is the only module that names the daemon's role method, `v1.peer.role {peer, role}`; roles never go through `v1.peer.set`, which takes only names and similar fields and refuses a `role`. `role_guard_tests.rs` reads the sources of `p2p/` and `commands/` and fails if any other file contains `"v1.peer.role"`, or if any `v1.peer.set` call carries a `"role"` key.
- It grants `full` in two cases: the acceptor, right after a device code was accepted, and the inviter, on `pair.succeeded` for a session recorded as a device pair (`launcher/p2p/device-pairing.json`). It may also demote to `restricted` (unlink). The module cannot send `admin`; an existing `admin` counts as a member.
- Friends stay `restricted`. A device code is `D-<daemon code>` (a link carries `kind=device`): the friend flow refuses it (`p2p.deviceCode`) and the device flow refuses a code without it (`p2p.notADeviceCode`). The daemon invite is unchanged.
- A failed promotion leaves the peer `restricted` and lists it as unfinished; only `p2p_device_finish_linking` retries it, and only for a listed id.
- Forgetting a device is: `x.members` maps the engine device id to the daemon peer (`p2p_device_members`), then `v1.peers.remove`, then the engine's `forget_device` (`p2p_device_remove`).
- `inbox::is_own_sync_traffic` accepts `lapis-sync-*` offers from `full` or `admin` peers; `p2p_friends` lists only `restricted` ones.
- Sync setup: when the daemon runs and `lapis-p2p-sync` is installed, its `daemon.controlAddress` is set to the daemon's control address through `set_extension_config` (only when it differs) each time the daemon starts or reconnects and on every link, so a moved pipe or socket heals itself; the first successful link adds its remote "My devices" once (`sync.notARemote` for a second add means it is already there).
- Sync status: the remote is not listed under "Cloud and folders". Its status is the chip in the My devices header: `ok` "Syncing with your devices", `degraded` "Some devices are offline", `offline` "Peer-to-peer is not running" (button to Settings > P2P), `error` with `remote.daemon-not-configured` "Repair" (`p2p_device_sync_repair`). Each device row shows its `x.members` state: `ok` "Up to date", `behind` "Catching up", `offline` "Offline", `stuck` "Stuck: <last pull>", plus `lastPullAt`. The extension reports no usage bar.

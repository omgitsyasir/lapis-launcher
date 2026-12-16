# p2p_offers commands

Peer-to-peer offers: what this device sends and what it is offered. TS types in `src/lib/p2p-types.ts`. Errors are `EngineError { code, message }`; any command fails with `p2p.daemon-unavailable` when the host or daemon link is not available.

### `p2p_offer_game`

- **Since**: `0.3.0`
- **Params**: `game_id: Uuid` (`gameId`), `friend_ids: Vec<String>` (`friendIds`)
- **Result**: `void`
- **Errors**: `p2p.not-friend` (a listed id is not a paired device); `p2p.not-shareable` (not in library, or not shareable); `p2p.game-running`; `p2p.overlay-present`; `p2p.files-changed`; `p2p.partial-send` (card delivered to only some friends); `p2p.rpc-error`; daemon errors.
- **Events**: `outgoingChanged`
- **Example**: `p2pOfferGame: (gameId, friendIds) => invoke('p2p_offer_game', { gameId, friendIds })`
- **Notes**: Prepares the game in a blocking task, builds or reuses a mirror of the install folder, shares it and delivers a game card to each friend. Can be slow and disk-heavy.

### `p2p_offer_extension`

- **Since**: `0.3.0`
- **Params**: `extension_id: String` (`extensionId`), `friend_ids: Vec<String>` (`friendIds`)
- **Result**: `void`
- **Errors**: `p2p.not-friend`; `p2p.not-shareable` (not installed, or cannot be shared); `p2p.partial-send`; `p2p.rpc-error`; daemon errors.
- **Events**: `outgoingChanged`
- **Example**: `p2pOfferExtension: (extensionId, friendIds) => invoke('p2p_offer_extension', { extensionId, friendIds })`
- **Notes**: Same flow as `p2p_offer_game` for an installed extension.

### `p2p_withdraw`

- **Since**: `0.3.0`
- **Params**: `share: String` (`share`), `friend_id: Option<String>` (`friendId`; omit for everyone)
- **Result**: `void`
- **Errors**: `p2p.daemon-unavailable`; daemon RPC errors.
- **Events**: `outgoingChanged`
- **Example**: `p2pWithdraw: (share, friendId) => invoke('p2p_withdraw', { share, friendId })`
- **Notes**: Takes one friend (or all) off the share and cancels their uploads. An unknown share is a successful no-op.

### `p2p_outgoing`

- **Since**: `0.3.0`
- **Params**: none
- **Result**: `OutgoingOffer[]` `{ share, kind, title, gameId, extensionId, version, withdrawn, withdrawnReason, friends[] }`.
- **Errors**: `p2p.daemon-unavailable` only (no host); the list itself cannot fail.
- **Events**: none (changes arrive as `outgoingChanged`)
- **Example**: `p2pOutgoing: () => invoke('p2p_outgoing')`
- **Notes**: Reads the local store of outgoing offers, merged with live transfer progress.

### `p2p_incoming`

- **Since**: `0.3.0`
- **Params**: none
- **Result**: `IncomingOffer[]` `{ offerId, from, kind, state, receivedAt, summary, error }`.
- **Errors**: `p2p.daemon-unavailable` only (no host).
- **Events**: none (changes arrive as `incomingChanged`)
- **Example**: `p2pIncoming: () => invoke('p2p_incoming')`
- **Notes**: Offers that arrived from friends; `state` is one of `pending | receiving | ready | installing | done | invalid | failed`. `lapis-sync-*` offers from own devices (peer role `full` or `admin`) are never listed; a `lapis-sync-*` offer from any other peer is auto-rejected like any non-card name.

### `p2p_accept`

- **Since**: `0.3.0`
- **Params**: `offer_id: String` (`offerId`)
- **Result**: `void`
- **Errors**: `p2p.bad-offer` ("That offer is not waiting for you.") if the id is invalid or the offer is not `pending`; `p2p.rpc-error` (inbox folder); daemon errors.
- **Events**: `incomingChanged`
- **Example**: `p2pAccept: (offerId) => invoke('p2p_accept', { offerId })`
- **Notes**: Approves the transfer (`v1.transfer.approve`) into a per-offer inbox folder (`extension-data/lapis-p2p/p2p/lapis/inbox/<offerId>`, passed as an explicit `directory`, not the daemon's `transfer.directory`, which is the sync inbox); only the card (up to 64 KiB) moves at this step. State becomes `receiving`. Never used for `lapis-sync-*` offers.

### `p2p_decline`

- **Since**: `0.3.0`
- **Params**: `offer_id: String` (`offerId`)
- **Result**: `void`
- **Errors**: `p2p.bad-offer`; daemon errors.
- **Events**: `incomingChanged`
- **Example**: `p2pDecline: (offerId) => invoke('p2p_decline', { offerId })`
- **Notes**: Rejects a `pending` offer with the daemon, or just dismisses one that is `ready`, `invalid` or `failed`; the offer is removed locally.

### `p2p_install_game`

- **Since**: `0.3.0`
- **Params**: `offer_id: String` (`offerId`), `destination: String` (`destination`, absolute library folder)
- **Result**: `void`
- **Errors**: `p2p.bad-offer` ("Pick a folder for the game.") for a blank or non-absolute destination; `p2p.bad-offer` if the offer is not `ready`/`failed` or is not a game; engine errors from `enqueue`.
- **Events**: `incomingChanged`; engine `transferChanged` as the install job runs
- **Example**: `p2pInstallGame: (offerId, destination) => invoke('p2p_install_game', { offerId, destination })`
- **Notes**: Enqueues an engine transfer into `<destination>/<game folder name>`; the job then appears in the Transfers list. The offer moves to `installing`, then `done` or `failed` (`p2p.transfer-failed`) when the job ends.

### `p2p_install_extension`

- **Since**: `0.3.0`
- **Params**: `offer_id: String` (`offerId`)
- **Result**: `InstalledExtension` (`src/lib/types.ts`); arrives disabled.
- **Errors**: `p2p.bad-offer` if the offer is not ready or not an extension; `p2p.transfer-failed`; engine extension-install errors.
- **Events**: `extensionProgress` (`offerId`, `bytesDone`, `bytesTotal`), `incomingChanged`
- **Example**: `p2pInstallExtension: (offerId) => invoke('p2p_install_extension', { offerId })`
- **Notes**: Installs the received extension through the engine; the user must still enable it.

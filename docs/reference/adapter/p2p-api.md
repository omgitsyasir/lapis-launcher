# P2pApi

Peer-to-peer sharing through the `lapis-p2p` extension. Source: `src/lib/p2p-types.ts`; live: `tauri-p2p.ts`; mock: `mock-p2p.ts` and `mock-p2p-offers.ts`. Events arrive on a separate stream (`subscribeP2p`, Tauri event `p2p-event`). Mock state starts `unavailable` and follows the extension's enabled switch: `starting`, then `running` after 1 s.

### `p2pStatus`

- **Since**: `0.3.0`
- **Signature**: `p2pStatus(): Promise<P2pStatus>`
- **Params**: none
- **Result**: State, device id and name, version, installed, enabled.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None.
- **Live**: [`p2p_status`](../commands/p2p.md#p2p_status) with no args
- **Mock**: Re-syncs with the extension switch first.
- **Notes**: None.

### `p2pRetry`

- **Since**: `0.3.0`
- **Signature**: `p2pRetry(): Promise<P2pStatus>`
- **Params**: none
- **Result**: The status after a retry.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None.
- **Live**: [`p2p_retry`](../commands/p2p.md#p2p_retry) with no args
- **Mock**: Returns the current status; retries nothing.
- **Notes**: None.

### `p2pSetEnabled`

- **Since**: `0.3.0`
- **Signature**: `p2pSetEnabled(enabled: boolean): Promise<void>`
- **Params**: `enabled`.
- **Result**: Resolves when set.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: p2p.not-installed, extension.notUsable. Mock: `p2p.not-installed`; `extension.notUsable` if the extension is not approved.
- **Events**: Mock: engine `extensionsChanged`; P2P `statusChanged` (`starting`, then `running`).
- **Live**: [`p2p_set_enabled`](../commands/p2p.md#p2p_set_enabled) with `{ enabled }`
- **Mock**: Flips the extension's `enabled`.
- **Notes**: None.

### `p2pSetDeviceName`

- **Since**: `0.3.0`
- **Signature**: `p2pSetDeviceName(name: string): Promise<void>`
- **Params**: `name`.
- **Result**: Resolves when set.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: Mock: `statusChanged`.
- **Live**: [`p2p_set_device_name`](../commands/p2p.md#p2p_set_device_name) with `{ name }`
- **Mock**: A blank name resets to the default mock name.
- **Notes**: None.

### `p2pForgetDevice`

- **Since**: `0.3.0`
- **Signature**: `p2pForgetDevice(): Promise<void>`
- **Params**: none
- **Result**: Resolves when forgotten.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: p2p.running. Mock: `p2p.running` unless the state is `unavailable`.
- **Events**: None.
- **Live**: [`p2p_forget_device`](../commands/p2p.md#p2p_forget_device) with no args
- **Mock**: Clears friends and resets the device name.
- **Notes**: None.

### `p2pPairStart`

- **Since**: `0.3.0`
- **Signature**: `p2pPairStart(mode: PairMode): Promise<PairingInfo>`
- **Params**: `mode`: `code` or `invite`.
- **Result**: `PairingInfo` (`sessionId`, `code` or `uri`, `expiresAt`).
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Mock: `p2p.daemon-unavailable` unless the service is running (mock; live behaviour TODO).
- **Events**: None.
- **Live**: [`p2p_pair_start`](../commands/p2p.md#p2p_pair_start) with `{ mode }`
- **Mock**: A fixed code or invite; expires in 5 minutes.
- **Notes**: None.

### `p2pPairAccept`

- **Since**: `0.3.0`
- **Signature**: `p2pPairAccept(codeOrUri: string, name?: string): Promise<Friend>`
- **Params**: `codeOrUri`; `name`: optional friend name.
- **Result**: The new `Friend`.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: p2p.wrong-code. Mock: `p2p.wrong-code` for empty input or input starting `wrong`; also `p2p.daemon-unavailable` unless the service is running (mock; live behaviour TODO).
- **Events**: Mock: `pairing` (ok), `friendsChanged`.
- **Live**: [`p2p_pair_accept`](../commands/p2p.md#p2p_pair_accept) with `{ codeOrUri, name }`
- **Mock**: Waits 800 ms, then adds a restricted, connected friend.
- **Notes**: None.

### `p2pPairCancel`

- **Since**: `0.3.0`
- **Signature**: `p2pPairCancel(sessionId: string): Promise<void>`
- **Params**: `sessionId`.
- **Result**: Resolves when cancelled.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None.
- **Live**: [`p2p_pair_cancel`](../commands/p2p.md#p2p_pair_cancel) with `{ sessionId }`
- **Mock**: Drops the session; never rejects.
- **Notes**: None.

### `p2pFriends`

- **Since**: `0.3.0`
- **Signature**: `p2pFriends(): Promise<Friend[]>`
- **Params**: none
- **Result**: The friends.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Mock: `p2p.daemon-unavailable` unless the service is running (mock; live behaviour TODO).
- **Events**: None.
- **Live**: [`p2p_friends`](../commands/p2p.md#p2p_friends) with no args
- **Mock**: Seeded by `mockFriends()` (empty in `empty` mode).
- **Notes**: None.

### `p2pRenameFriend`

- **Since**: `0.3.0`
- **Signature**: `p2pRenameFriend(deviceId: string, name: string): Promise<void>`
- **Params**: `deviceId`; `name`.
- **Result**: Resolves when renamed.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: p2p.not-friend. Mock: `p2p.not-friend`; also `p2p.daemon-unavailable` unless the service is running (mock; live behaviour TODO).
- **Events**: Mock: `friendsChanged`.
- **Live**: [`p2p_rename_friend`](../commands/p2p.md#p2p_rename_friend) with `{ deviceId, name }`
- **Mock**: A blank name keeps the old one.
- **Notes**: None.

### `p2pRemoveFriend`

- **Since**: `0.3.0`
- **Signature**: `p2pRemoveFriend(deviceId: string): Promise<void>`
- **Params**: `deviceId`.
- **Result**: Resolves when removed.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: p2p.not-friend. Mock: `p2p.not-friend`; also `p2p.daemon-unavailable` unless the service is running (mock; live behaviour TODO).
- **Events**: Mock: `friendsChanged`, `outgoingChanged`, `incomingChanged`.
- **Live**: [`p2p_remove_friend`](../commands/p2p.md#p2p_remove_friend) with `{ deviceId }`
- **Mock**: Also drops that friend's offers.
- **Notes**: None.

### `p2pOfferGame`

- **Since**: `0.3.0`
- **Signature**: `p2pOfferGame(gameId: string, friendIds: string[]): Promise<void>`
- **Params**: `gameId`; `friendIds`: device ids.
- **Result**: Resolves when offered.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: p2p.game-running, p2p.overlay-present, p2p.not-shareable, p2p.files-changed. Mock: the same codes, `p2p.not-friend` for an unknown recipient, and `p2p.daemon-unavailable` unless the service is running (mock; live behaviour TODO).
- **Events**: Mock: `outgoingChanged` (repeatedly while the upload progresses).
- **Live**: [`p2p_offer_game`](../commands/p2p_offers.md#p2p_offer_game) with `{ gameId, friendIds }`
- **Mock**: Waits 900 ms; the game `neon-courier` always fails with `p2p.files-changed`. Simulates upload to the first recipient (6.4 GB total, three steps 1 s apart).
- **Notes**: None.

### `p2pOfferExtension`

- **Since**: `0.3.0`
- **Signature**: `p2pOfferExtension(extensionId: string, friendIds: string[]): Promise<void>`
- **Params**: `extensionId`; `friendIds`.
- **Result**: Resolves when offered.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: p2p.not-shareable. Mock: `p2p.not-shareable` unless the extension is approved; also `p2p.daemon-unavailable` unless the service is running (mock; live behaviour TODO).
- **Events**: Mock: `outgoingChanged`.
- **Live**: [`p2p_offer_extension`](../commands/p2p_offers.md#p2p_offer_extension) with `{ extensionId, friendIds }`
- **Mock**: No transfer progress is simulated.
- **Notes**: None.

### `p2pWithdraw`

- **Since**: `0.3.0`
- **Signature**: `p2pWithdraw(share: string, friendId?: string): Promise<void>`
- **Params**: `share`: share id; `friendId`: withdraw only from this friend.
- **Result**: Resolves when withdrawn.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Mock: `p2p.daemon-unavailable` unless the service is running (mock; live behaviour TODO).
- **Events**: Mock: `outgoingChanged`.
- **Live**: [`p2p_withdraw`](../commands/p2p_offers.md#p2p_withdraw) with `{ share, friendId }`
- **Mock**: An unknown share is a silent no-op.
- **Notes**: None.

### `p2pOutgoing`

- **Since**: `0.3.0`
- **Signature**: `p2pOutgoing(): Promise<OutgoingOffer[]>`
- **Params**: none
- **Result**: Outgoing shares.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Mock: `p2p.daemon-unavailable` unless the service is running (mock; live behaviour TODO).
- **Events**: None.
- **Live**: [`p2p_outgoing`](../commands/p2p_offers.md#p2p_outgoing) with no args
- **Mock**: A game share shows `withdrawn` while the game is Running or has an emulator applied.
- **Notes**: None.

### `p2pIncoming`

- **Since**: `0.3.0`
- **Signature**: `p2pIncoming(): Promise<IncomingOffer[]>`
- **Params**: none
- **Result**: Incoming offers.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Mock: `p2p.daemon-unavailable` unless the service is running (mock; live behaviour TODO).
- **Events**: None.
- **Live**: [`p2p_incoming`](../commands/p2p_offers.md#p2p_incoming) with no args
- **Mock**: Seeded by `mockIncoming()` (empty in `empty` mode).
- **Notes**: None.

### `p2pAccept`

- **Since**: `0.3.0`
- **Signature**: `p2pAccept(offerId: string): Promise<void>`
- **Params**: `offerId`.
- **Result**: Resolves when the offer is ready to install.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: p2p.bad-offer. Mock: `p2p.bad-offer` for an unknown or already answered offer; also `p2p.daemon-unavailable` unless the service is running (mock; live behaviour TODO).
- **Events**: Mock: `incomingChanged` (`receiving`, then `ready`).
- **Live**: [`p2p_accept`](../commands/p2p_offers.md#p2p_accept) with `{ offerId }`
- **Mock**: Waits 1 s.
- **Notes**: None.

### `p2pDecline`

- **Since**: `0.3.0`
- **Signature**: `p2pDecline(offerId: string): Promise<void>`
- **Params**: `offerId`.
- **Result**: Resolves when declined.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: p2p.bad-offer. Mock: `p2p.bad-offer`; also `p2p.daemon-unavailable` unless the service is running (mock; live behaviour TODO).
- **Events**: Mock: `incomingChanged`.
- **Live**: [`p2p_decline`](../commands/p2p_offers.md#p2p_decline) with `{ offerId }`
- **Mock**: Removes the offer.
- **Notes**: None.

### `p2pInstallGame`

- **Since**: `0.3.0`
- **Signature**: `p2pInstallGame(offerId: string, destination: string): Promise<void>`
- **Params**: `offerId`; `destination`: library folder.
- **Result**: Resolves once the transfer is queued.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: p2p.bad-offer. Mock: `p2p.bad-offer` unless a game offer in state `ready`; also `p2p.daemon-unavailable` unless the service is running (mock; live behaviour TODO).
- **Events**: Mock: `incomingChanged`, `gameStateChanged` (Transferring, then Installed), `transferChanged` (several).
- **Live**: [`p2p_install_game`](../commands/p2p_offers.md#p2p_install_game) with `{ offerId, destination }`
- **Mock**: Adds a `Transferring` game and a `Swarm` job that progresses 30, 60, 90, 100 percent at 1 s steps, then makes the game Installed with a `Play` action.
- **Notes**: The job then shows up in the Transfers list.

### `p2pInstallExtension`

- **Since**: `0.3.0`
- **Signature**: `p2pInstallExtension(offerId: string): Promise<InstalledExtension>`
- **Params**: `offerId`.
- **Result**: The installed extension (disabled, unapproved).
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: p2p.bad-offer. Mock: `p2p.bad-offer` unless an extension offer in state `ready`; an install failure restores the offer to `ready`; also `p2p.daemon-unavailable` unless the service is running (mock; live behaviour TODO).
- **Events**: Mock: `incomingChanged`; P2P `extensionProgress` (3 steps); engine `extensionsChanged`.
- **Live**: [`p2p_install_extension`](../commands/p2p_offers.md#p2p_install_extension) with `{ offerId }`
- **Mock**: Installs through the mock `installExtensionFile` with a fake inbox path.
- **Notes**: None.

### `pickLibraryFolder`

- **Since**: `0.3.0`
- **Signature**: `pickLibraryFolder(): Promise<string | null>`
- **Params**: none
- **Result**: The library folder, or `null` if cancelled.
- **Errors**: Never rejects.
- **Events**: None.
- **Live**: No command, client-side: `open({directory: true})`.
- **Mock**: Always `C:\Games`.
- **Notes**: None.

### `subscribeP2p`

- **Since**: `0.3.0`
- **Signature**: `subscribeP2p(handler: (event: P2pEvent) => void): Promise<() => void>`
- **Params**: `handler`.
- **Result**: An unsubscribe function.
- **Errors**: Does not reject in practice.
- **Events**: Subscribes to `P2pEvent`: `statusChanged`, `friendsChanged`, `pairing`, `incomingChanged`, `outgoingChanged`, `extensionProgress`.
- **Live**: No command; `listen('p2p-event')`.
- **Mock**: Handlers in a `Set`; events cloned and delivered after one macrotask.
- **Notes**: None.

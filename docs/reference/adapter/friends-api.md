# FriendsApi

Friends, their documents and invites (P9-launcher-01a: the data layer; the Friends page is P9-launcher-01b). Source: `src/lib/friends-types.ts`; live: `adapter/tauri-friends.ts`; mock: `adapter/mock-friends.ts` (with `mock-friend-events.ts`, `mock/friend-people.ts`, `mock/friend-docs.ts`); state in `stores/friends.svelte.ts`, `stores/friend-actions.svelte.ts` and `stores/friend-avatars.svelte.ts`. Spec: contract `p9-identity-friends.md` (P9-core-03 and the host-facing details). Times are epoch milliseconds.

Live: `friendDocuments` and `acceptRotation` invoke their commands; every other method invokes nothing and rejects `{code: 'lapis.needsCore', data: {needs: '0.1.0-beta.12'}}` until that core pin (`core-gate.ts`).

Mock URL flags (`?friends=`, a comma list; unknown values are ignored; default is the 8-person cast): `empty` (no friends at all), `incoming` (a request from "Sorrel Vane" arrives 2 s after load), `collision` and `collision-keep` (2 s after load the second "Wren Alderfield" turns out to share my Steam id; `shouldChange` true or false), `rotation` (2 s after load "Pip Lanternwright" announces a key rotation), `live` (3 s after load the offline Wren comes online and Tamsin Quillfeather goes offline, so the list re-sorts both by event), `no-transport` (`createInvite` and `acceptInvite` fail with `friends.noTransport`). A paired device with no name is shown everywhere as `Unnamed device · <first 7 characters of its id>` (`device-label.ts`). Send flags (P9-launcher-01c; any of them starts `lapis-p2p` switched on, running about 1 s after load, and gives Tamsin Quillfeather the p2p device `TQF3K7M-LW2RXPA-9CBNH4D-ZE6Y1GU` and Orla Brindlecombe a disconnected one; no method or event was added): `send-one` (Tamsin has one device on the local network; the baseline of every send flag), `send-many` (a second device `HX2PL9A-8MVKD3Q-RT5ZW7N-CJ4B6YE` through a relay, so the sender must pick), `send-offline` (her one device is disconnected), `send-nopath` (her device keeps dialing and Pip Lanternwright has no daemon entry), `offer` (a pending game offer from Tamsin's device waits for Accept or Decline; it never accepts itself), `offer-later` (a second pending game offer, "Heron Hollow", arrives about 3 s after the service runs, so the "wants to send you a game" toast fires; the toast's Review opens the Friends page scrolled to "Offers for you" and focuses it; the offer waits for a click), `sending` (a share of `tidewake` to Tamsin at 45% that runs on to 100%), `sent` (the same share at 100%). If several scenes are named, `send-nopath` replaces `send-offline`, which replaces `send-many`. With none of them the friends, their devices and the daemon's list are unchanged. `?mock=empty` gives friends with no game data and no invented game names. The only invite that works is the payload `lapis-friend-fennick-dray` (`MOCK_INVITE_PAYLOAD`), raw or as the link text of `inviteText()`.

## What the contract left open, and how it was settled

The shapes follow the contract's "host-facing details" section. Two choices are the launcher's own:

- **No QR code.** No QR encoder exists in the repo, adding one needs a new dependency or about 250 hand-written lines, and the receiving side has no scanner (the webview has no barcode API on desktop), so a QR would only reach a phone that cannot open it. The invite is the link text core makes.
- **Mock-only rules.** `setFriendNickname` refuses more than 64 code points with `document.invalid` (`/nickname`); core does not say. `acceptFriend` on a person who is not `incoming` does nothing.

## The Friends page (P9-launcher-01b)

Components in `components/friends/` read only `FriendRow` views and the stores; no core shape is parsed in a component. Pure logic: `friend-invite.ts`, `friend-compare.ts`. State: `stores/friend-invites.svelte.ts`, `stores/friend-view.svelte.ts`. No adapter method or event was added.

- **Invite link.** The launcher does not build it: it shows and copies core's `text` (`lapis://friend?v=1&i=<base64url(payload)>`) and the raw `payload` as the code. The scheme is not registered with the OS, so a link is pasted, never clicked.
- **Pasting.** `parseInvite` trims the text and refuses, before the engine is asked: empty text, text over 4096 characters, a `lapis://pair...` link or a `D-` device code ("That is a device pairing link, not a friend invite."), and any other URL scheme. A `lapis://friend` link or a bare payload goes to `acceptInvite` as it is.
- **TTL choices.** 1 hour, 1 day (the default) and 7 days; none above `MAX_INVITE_TTL_SECONDS` (7 days). The expiry shown is core's `expiresAtMs`, not computed by the launcher; open invites come from `invites()` and can be cancelled with `cancelInvite`.
- **Stats comparison.** A game is a row only when its canonical id is in the library (`library.games`) and in the friend's stats. My side comes from `my_documents().stats` (read once when the profile dialog opens); a game my document does not list shows 0 time and no achievements. Percent is `round(unlocked / total * 100)`, null when the total is 0 or missing. Rows sort by combined seconds, then name, at most 100; "More time" marks the side with more seconds. A friend's rare unlocks show whether I have each one only when my document has a rare list for that game.
- **Mock sample payload for "Add with a code".** Link: `lapis://friend?v=1&i=bGFwaXMtZnJpZW5kLWZlbm5pY2stZHJheQ`. Bare payload: `lapis-friend-fennick-dray` (`MOCK_INVITE_PAYLOAD`).

### `friends`

- **Since**: `0.4.0`
- **Signature**: `friends(): Promise<FriendDto[]>`
- **Params**: None.
- **Result**: `[{userId, fingerprint, state, nickname?, displayName?, avatarHash?, online, lastSeenMs?, inGame?, addedAtMs, pendingRotation?, devices}]`; `state` is `outgoing`, `incoming`, `friend` or `blocked`.
- **Errors**: `identity.none`. Live: `lapis.needsCore`.
- **Events**: `friendChanged`, `friendPresenceChanged`.
- **Live**: none: `lapis.needsCore` until core 0.1.0-beta.12 (`core-gate.ts`).
- **Mock**: The cast of `mock/friend-people.ts` (8 people), or none with `?friends=empty`.
- **Notes**: `online` follows core's 5-minute direct-contact rule. `devices` comes from the friend's certificates (no names). Everything a view shows goes through `friend-rows.ts`.

### `friendDocuments`

- **Since**: `0.4.0`
- **Signature**: `friendDocuments(userId: string): Promise<FriendDocuments>`
- **Params**: `userId`.
- **Result**: `{profile?, presence?, stats?, updatedAtMs?, viaRelay}`. A pending friend (`outgoing` or `incoming`) has the `profile` from their `hello` and nothing else.
- **Errors**: `friends.unknown`, `friends.blocked`, `identity.none`.
- **Events**: `friendDocumentsChanged` when they change.
- **Live**: `friend_documents` `{userId}`; core's null fields are left out (`tauri-documents-map.ts`).
- **Mock**: Built from the library's real games: the game they play is an installed one, their stats list about two thirds of the library, `rare` comes from real achievement percentages. An empty library gives no game and no stats games.
- **Notes**: Names are untrusted text and colours untrusted values; `friend-rows.ts` cleans them.

### `createInvite`

- **Since**: `0.4.0`
- **Signature**: `createInvite(ttlSeconds: number): Promise<Invite>`
- **Params**: `ttlSeconds`: 60 to 604800 (7 days).
- **Result**: `{inviteId, payload, text, expiresAtMs}`. `text` is core's link form `lapis://friend?v=1&i=<base64url(payload)>`; the window never builds it.
- **Errors**: `invite.invalid` with `data.paths: ["/ttlSeconds"]`, `friends.noTransport`, `identity.none`. Live: `lapis.needsCore`.
- **Events**: None.
- **Live**: none: `lapis.needsCore` until core 0.1.0-beta.12 (`core-gate.ts`).
- **Mock**: `payload` is `lapis-friend-own-<n>`. `?friends=no-transport` fails with `friends.noTransport`.
- **Notes**: There is no QR code: no QR encoder exists in the repo, adding one needs a new dependency or about 250 hand-written lines, and the receiving side has no scanner (the webview has no barcode API on desktop), so a QR would only reach a phone that cannot open it.

### `invites`

- **Since**: `0.4.0`
- **Signature**: `invites(): Promise<InviteSummary[]>`
- **Params**: None.
- **Result**: `[{inviteId, createdAtMs, expiresAtMs}]`, the open invites.
- **Errors**: `identity.none`. Live: `lapis.needsCore`.
- **Events**: None.
- **Live**: none: `lapis.needsCore` until core 0.1.0-beta.12 (`core-gate.ts`).
- **Mock**: The invites made in this session that have not run out.
- **Notes**: Invites sync to the user's own devices.

### `cancelInvite`

- **Since**: `0.4.0`
- **Signature**: `cancelInvite(inviteId: string): Promise<void>`
- **Params**: `inviteId`.
- **Result**: Nothing.
- **Errors**: `identity.none`. Live: `lapis.needsCore`.
- **Events**: None.
- **Live**: none: `lapis.needsCore` until core 0.1.0-beta.12 (`core-gate.ts`).
- **Mock**: Forgets the invite.
- **Notes**: A `hello` that later carries the cancelled secret becomes `incoming`.

### `acceptInvite`

- **Since**: `0.4.0`
- **Signature**: `acceptInvite(textOrPayload: string): Promise<string>`
- **Params**: `textOrPayload`: the link text or the raw payload.
- **Result**: The inviter's user id.
- **Errors**: `invite.expired`, `invite.used`, `invite.invalid`, `friends.blocked`, `friends.noTransport`, `identity.none`. Live: `lapis.needsCore`.
- **Events**: `friendChanged` (`outgoing`, then `friend`).
- **Live**: none: `lapis.needsCore` until core 0.1.0-beta.12 (`core-gate.ts`).
- **Mock**: The one payload that works is `lapis-friend-fennick-dray` (`MOCK_INVITE_PAYLOAD`), raw or as its link text. It adds "Fennick Dray" as `outgoing` and 3 seconds later as `friend`. A payload containing `expired` gives `invite.expired`, one containing `used` gives `invite.used`, an own invite or anything else gives `invite.invalid`.
- **Notes**: A second accept of the working payload gives `invite.used`.

### `acceptFriend`

- **Since**: `0.4.0`
- **Signature**: `acceptFriend(userId: string): Promise<void>`
- **Params**: `userId` of an `incoming` friend.
- **Result**: Nothing.
- **Errors**: `friends.unknown`, `identity.none`. Live: `lapis.needsCore`.
- **Events**: `friendChanged` (`friend`).
- **Live**: none: `lapis.needsCore` until core 0.1.0-beta.12 (`core-gate.ts`).
- **Mock**: Moves an incoming person to `friend`.
- **Notes**: Both sides have to accept.

### `removeFriend`

- **Since**: `0.4.0`
- **Signature**: `removeFriend(userId: string): Promise<void>`
- **Params**: `userId`.
- **Result**: Nothing.
- **Errors**: `friends.unknown`, `identity.none`. Live: `lapis.needsCore`.
- **Events**: `friendChanged` with `state: "none"`.
- **Live**: none: `lapis.needsCore` until core 0.1.0-beta.12 (`core-gate.ts`).
- **Mock**: Deletes the record.
- **Notes**: Core deletes their documents, revokes our token for them and tells them.

### `blockFriend`

- **Since**: `0.4.0`
- **Signature**: `blockFriend(userId: string): Promise<void>`
- **Params**: `userId`.
- **Result**: Nothing.
- **Errors**: `friends.unknown`, `identity.none`. Live: `lapis.needsCore`.
- **Events**: `friendChanged` (`blocked`).
- **Live**: none: `lapis.needsCore` until core 0.1.0-beta.12 (`core-gate.ts`).
- **Mock**: Sets the state to `blocked`.
- **Notes**: A blocked user's messages are dropped without an answer.

### `unblockFriend`

- **Since**: `0.4.0`
- **Signature**: `unblockFriend(userId: string): Promise<void>`
- **Params**: `userId` of a blocked person.
- **Result**: Nothing.
- **Errors**: `friends.unknown`, `identity.none`. Live: `lapis.needsCore`.
- **Events**: `friendChanged` with `state: "none"`.
- **Live**: none: `lapis.needsCore` until core 0.1.0-beta.12 (`core-gate.ts`).
- **Mock**: Deletes the record.
- **Notes**: The record is deleted as if they were never known; a later `hello` from them is `incoming`.

### `setFriendNickname`

- **Since**: `0.4.0`
- **Signature**: `setFriendNickname(userId: string, nickname: string | null): Promise<void>`
- **Params**: `userId`; `nickname`: trimmed, empty or `null` clears it.
- **Result**: Nothing.
- **Errors**: `friends.unknown`, `document.invalid` (mock: over 64 code points, `data.paths: ["/nickname"]`), `identity.none`. Live: `lapis.needsCore`.
- **Events**: `friendChanged` in the mock.
- **Live**: none: `lapis.needsCore` until core 0.1.0-beta.12 (`core-gate.ts`).
- **Mock**: Keeps the nickname on the record.
- **Notes**: A nickname is the row's label; it ends the need for a fingerprint next to a shared name.

### `storeIdCollisions`

- **Since**: `0.4.0`
- **Signature**: `storeIdCollisions(): Promise<StoreIdCollision[]>`
- **Params**: None.
- **Result**: `[{namespace, friendUserId, shouldChange}]`. `shouldChange` is true for the user whose device list has the later `createdAtMs`; on equal dates, the larger user id.
- **Errors**: `identity.none`. Live: `lapis.needsCore`.
- **Events**: `storeIdCollision`.
- **Live**: none: `lapis.needsCore` until core 0.1.0-beta.12 (`core-gate.ts`).
- **Mock**: Compares this device's Steam account id with each friend's profile `storeIds`. `?friends=collision` gives the second Wren my id and an older device list (`shouldChange` true); `collision-keep` a newer one (false). Changing the Steam id clears it.
- **Notes**: Core compares only `id`, by equality.

### `acceptRotation`

- **Since**: `0.4.0`
- **Signature**: `acceptRotation(oldUserId: string, newUserId: string): Promise<void>`
- **Params**: `oldUserId`: the friend's current id, which has a `pendingRotation`. `newUserId`: the `pendingRotation.newUserId` the user was shown.
- **Result**: Nothing.
- **Errors**: `friends.unknown` (no rotation pending), `friends.rotationMismatch` (the pending one names another new id; nothing changes), `identity.none`.
- **Events**: `friendRotated`.
- **Live**: `accept_rotation` `{oldUserId, newUserId}`.
- **Mock**: Re-keys the record to the new id and keeps the nickname. Only Pip Lanternwright has a pending rotation, with `?friends=rotation`.
- **Notes**: `FriendDto.pendingRotation` survives restarts. After this, `userId` is the new id.

# ProfileApi

The user's own profile documents and privacy settings (P9-launcher-01a, the Identity page). Source: `src/lib/profile-types.ts`; live: `adapter/tauri-friends.ts`; mock: `adapter/mock-profile.ts` (composed by `adapter/mock-friends.ts`); state in `stores/profile.svelte.ts`. Spec: contract `p9-identity-friends.md` (P9-core-02 and its host-facing details). Times are epoch milliseconds.

Live: every method rejects with `{code: 'identity.unavailable', ...}` until the P9 core pin. The Identity page then shows only the Steam account section, as before.

Mock: `?identity=none|ready` (default `ready`); every call answers `identity.none` when the identity is not ready. `?mock=empty` gives an empty library, so the user's stats have no games. The wizard's `setProfileName` also sets the profile name here.

### `myDocuments`

- **Since**: `0.4.0`
- **Signature**: `myDocuments(): Promise<MyDocuments>`
- **Params**: None.
- **Result**: `{profile?, presence?, stats, publishedAtMs?}`. `stats` is always there once the identity is ready; `profile` is absent until `set_profile`.
- **Errors**: `identity.none`.
- **Events**: None.
- **Live**: core `my_documents()`; not wired, rejects `identity.unavailable`.
- **Mock**: The profile is seeded as "Player" (so the page has something to show); `stats` is built from the library's real playtime and unlocked achievements.
- **Notes**: Times are epoch milliseconds.

### `setProfile`

- **Since**: `0.4.0`
- **Signature**: `setProfile(input: ProfileInput): Promise<void>`
- **Params**: `input`: `{displayName, statusText?, accent?}`, a full replacement. `relay` is not part of it; it lives in the identity settings.
- **Result**: Nothing.
- **Errors**: `document.invalid` with `data.paths` (`/displayName`: empty after trim or over 64 code points; `/statusText`: over 140; `/accent`: not `#rrggbb` lower-case), `identity.none`.
- **Events**: None.
- **Live**: core `set_profile(ProfileInput)`; not wired, rejects `identity.unavailable`.
- **Mock**: The same checks, lengths counted in code points (an emoji counts 1).
- **Notes**: The window refuses the same cases before it calls.

### `setAvatar`

- **Since**: `0.4.0`
- **Signature**: `setAvatar(bytes: Uint8Array): Promise<AvatarInfo>`
- **Params**: `bytes`: a PNG or WebP of at most 256 KiB and 512 x 512, already re-encoded by the window.
- **Result**: `{hash, format, size, width, height}`.
- **Errors**: `avatar.invalid`, `identity.none`.
- **Events**: None.
- **Live**: core `set_avatar(bytes)`; not wired, rejects `identity.unavailable`.
- **Mock**: Runs the same header checks (`avatar-check.ts`); the hash is FNV, not BLAKE3.
- **Notes**: Core checks magic bytes, size and header dimensions without decoding. The window re-encodes with a canvas (`avatar-canvas.ts`, `avatar-fit.ts`): WebP first, PNG when the webview cannot encode WebP.

### `clearAvatar`

- **Since**: `0.4.0`
- **Signature**: `clearAvatar(): Promise<void>`
- **Params**: None.
- **Result**: Nothing.
- **Errors**: `identity.none`.
- **Events**: None.
- **Live**: core `clear_avatar()`; not wired, rejects `identity.unavailable`.
- **Mock**: Drops the avatar from the profile.
- **Notes**: "Remove photo" on the Identity page.

### `avatar`

- **Since**: `0.4.0`
- **Signature**: `avatar(hash: string): Promise<Uint8Array>`
- **Params**: `hash`: an avatar hash from a profile document.
- **Result**: The bytes of any avatar core holds, our own and a friend's.
- **Errors**: `avatar.unknown`, `identity.none`.
- **Events**: None.
- **Live**: core `avatar(hash)`; not wired, rejects `identity.unavailable`.
- **Mock**: Our own avatar, or a friend's generated PNG.
- **Notes**: Replaces `friend_avatar`. The window checks the bytes again (`checkAvatar`) before it makes an object URL (`stores/friend-avatars.svelte.ts`).

### `identitySettings`

- **Since**: `0.4.0`
- **Signature**: `identitySettings(): Promise<IdentitySettings>`
- **Params**: None.
- **Result**: `{deviceVisibility: 'type' | 'name' | 'hidden', relay: {profile, stats}}`.
- **Errors**: `identity.none`.
- **Events**: None.
- **Live**: core `identity_settings()`; not wired, rejects `identity.unavailable`.
- **Mock**: Starts as `type` with both relay switches on.
- **Notes**: `relay` lives only here; core copies it into the published `profile.relay`.

### `setIdentitySettings`

- **Since**: `0.4.0`
- **Signature**: `setIdentitySettings(changes: Partial<IdentitySettings>): Promise<IdentitySettings>`
- **Params**: `changes`: `{deviceVisibility?, relay?}`.
- **Result**: The settings after the change.
- **Errors**: `identity.none`.
- **Events**: None.
- **Live**: core `set_identity_settings({deviceVisibility?, relay?})`; not wired, rejects `identity.unavailable`.
- **Mock**: Merges into memory.
- **Notes**: The Privacy section applies each switch at once.

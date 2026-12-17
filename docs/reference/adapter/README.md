# Adapter reference

The window never talks to the engine directly. It calls `api`, an object typed as `LapisApi` (`src/lib/types.ts`), exported from `src/lib/api.ts`. Two implementations exist: the live one (Tauri commands) and an in-memory mock for the browser preview.

## How `api.ts` picks an implementation

- `isTauri` is true when `window.__TAURI_INTERNALS__` exists.
- `api = isTauri ? tauriApi : createMockApi(mockMode)`.
- Inside Tauri there is no fallback to the mock: an engine that did not open is an error to show.
- `isPreviewData` is `!isTauri`; the UI uses it to mark mock data.
- `mockMode` comes from the `?mock=` URL parameter: `empty` (no games, no extensions, no friends), `sample` (seeded library), anything else is `auto`.
- `toEngineError(error)` normalises a rejection to `{code, message}`; unknown errors become code `internal`.

## Files

- Live: `src/lib/adapter/tauri.ts` (core, registry and transfers, library edit, extensions, play, updates, search, user details, setup, scripts), `tauri-p2p.ts` (P2pApi), `tauri-connection.ts` (ConnectionApi), `tauri-compat.ts` (CompatApi, ProcessorApi, VersionApi), `tauri-achievements.ts` (AchievementSourcesApi), `tauri-discord.ts` (GameExtensionSettingsApi, DiscordStatusApi, DiscordPresenceApi), `tauri-sync.ts` (SyncApi), `tauri-user-identity.ts` (UserIdentityApi), `tauri-profile.ts` (ProfileApi, with `tauri-documents-map.ts`), `tauri-friends.ts` (FriendsApi); the calls that wait for core 0.1.0-beta.12 reject `lapis.needsCore` (`src/lib/core-gate.ts`); `tauri.ts` itself refuses `HostSettingsApi` and `StorageApi`.
- Mock: `src/lib/adapter/mock.ts` composes `mock-edit.ts`, `mock-details.ts`, `mock-compat.ts`, `mock-processor.ts`, `mock-versions.ts`, `mock-setup.ts`, `mock-scripts.ts`, `mock-installs.ts`, `mock-extension-config.ts`, `mock-game-settings.ts`, `mock-discord.ts` (with `mock-presence-text.ts`), `mock-host-settings.ts`, `mock-storage.ts`, `mock-p2p.ts` (with `mock-p2p-offers.ts`), `mock-connection.ts` (a stub), `mock-play.ts` (with `mock-emulator.ts`), `mock-achievements.ts`, `mock-search.ts`, `mock-acquire.ts` (registry and enqueue; the registry is `src/lib/mock/registry.ts`) and `mock-sync.ts` (with `mock-sync-seed.ts`) and `mock-updates.ts` and `mock-p9.ts` (the P9 half: `mock-user-identity.ts` with `mock-join-approval.ts` and `mock-store-migration.ts`, and `mock-friends.ts` with `mock-profile.ts`, `mock-friend-events.ts`, `mock/friend-people.ts` and `mock/friend-docs.ts`).

## Interface docs

Each file documents every method of one interface, one `###` heading per method.

- [lapis-api.md](lapis-api.md): members declared directly on `LapisApi`.
- [library-edit-api.md](library-edit-api.md): `LibraryEditApi`.
- [extension-install-api.md](extension-install-api.md): `ExtensionInstallApi`.
- [extension-config-api.md](extension-config-api.md): `ExtensionConfigApi`.
- [play-api.md](play-api.md): `PlayApi`.
- [p2p-api.md](p2p-api.md): `P2pApi`.
- [connection-api.md](connection-api.md): `ConnectionApi` (reachability settings and status of the peer-to-peer daemon).
- [update-api.md](update-api.md): `UpdateApi`.
- [sync-api.md](sync-api.md): `SyncApi` (sync, remotes, devices, save nodes, pending actions).
- [search-api.md](search-api.md): `SearchApi`.
- [user-details-api.md](user-details-api.md): `UserDetailsApi`.
- [game-setup-api.md](game-setup-api.md): `GameSetupApi`.
- [scripts-api.md](scripts-api.md): `ScriptsApi`.
- [compat-api.md](compat-api.md): `CompatApi`.
- [version-api.md](version-api.md): `VersionApi`.
- [processor-api.md](processor-api.md): `ProcessorApi`.
- [achievement-sources-api.md](achievement-sources-api.md): `AchievementSourcesApi`.
- [config-paths-api.md](config-paths-api.md): `ConfigPathsApi`.
- [host-settings-api.md](host-settings-api.md): `HostSettingsApi` (settings kept in step across devices; the Appearance sync toggle).
- [storage-api.md](storage-api.md): `StorageApi` (space used per category; Settings > Data & storage).
- [user-identity-api.md](user-identity-api.md): `UserIdentityApi` (the P9 user identity and the welcome wizard).
- [profile-api.md](profile-api.md): `ProfileApi` (the user's profile, avatar and privacy settings; Settings > Identity).
- [friends-api.md](friends-api.md): `FriendsApi` (friends, their documents, invites, store-id collisions).
- [game-extension-settings-api.md](game-extension-settings-api.md): `GameExtensionSettingsApi` (per-game extension settings; the Discord presence options) `DiscordStatusApi` (the live status chip) and `DiscordPresenceApi` (the `#token` texts of the preview game).

Rust command pages are linked as `../commands/<module>.md#<fn_name>`.

## Entry fields

- **Since**: launcher version the entry was documented against (`0.3.0` for all; earlier history is not derived).
- **Live**: the Tauri command and the argument object, or "no command, client-side" for dialogs and constants.
- **Mock**: how the mock differs.

## Live versus mock

- Live calls are one `invoke` each; arguments are camelCase objects. Games returned by the engine carry absolute file paths and are mapped to URLs with `convertFileSrc` (`withUrls`).
- Live rejections are `EngineError` objects `{code, message}`. The mock throws the same shape, but only for the cases it implements, so its set of codes is smaller.
- Mock state lives in memory and resets on reload. Every call except `assetUrl` waits for the library to load.
- Mock events are delivered one macrotask after the call that caused them; they are a subset of the engine's events.
- The mock simulates delays and progress only where noted: extension install (800 ms), metadata refresh (1.5 s), search (150-250 ms), processor re-run (1.2 s), P2P start (1 s), P2P transfers (steps 1 s apart). Nothing is executed, downloaded or written to disk.
- Native dialogs (`pick*`) return fixed Windows paths in the mock.
- The mock models a Windows host: paths such as `C:\Games`, and `sh` scripts are refused.
- `playtimeDays` is the engine's play history live (365 dense days, `null` if it could not be read) and fixed data in the mock.
- `updateProvider` is always `false` live (v0.3.0 has no updater) but `true` for some mock games.
- Mock fixtures flag some behaviours by game role or id (protected title, multiplayer-only, no Steam DLL, `neon-courier` changed on disk) and by magic inputs (query `fail`, repo prefixes `fail/` and `limit/`, pairing code starting `wrong`).

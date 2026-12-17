# presence_text commands

The texts of a game's status line for Settings > Discord's preview (`src-tauri/src/commands/presence_text.rs`). A thin wrapper over `engine.presence_text`; the strings are untrusted display text and are never logged.

### `presence_text`

- **Since**: `0.4.0`
- **Params**: `{ gameId: string (UUID), language: string }`. `language` is a BCP 47 tag; the launcher asks for `en`.
- **Result**: `PresenceTextDto | null`: `{ provider, format, language, tokens, fallback?, fetchedAtMs, maxAgeSeconds }`, where `tokens` maps a Steam localisation token (`#Status_Lobby`) to its text and `fallback` (`{ language, tokens }`) holds texts in another language for what `tokens` lacks. `null` when no metadata provider of the game has any.
- **Errors**: `game.notFound`; `engine.invalidLanguageTag`; the engine's startup error if it did not open.
- **Events**: none.
- **Example**: `presenceText: (gameId, language) => invoke('presence_text', { gameId, language })`
- **Notes**: Needs core `v0.1.0-beta.10`. The engine answers from a device-local cache (a fresh entry at once, an expired one at once while it refreshes, otherwise the first fetch is waited for at most 10 seconds). The window resolves the tokens with `src/lib/discord-presence-text.ts`, which follows the rules of `lapis-discord` 0.1.0-beta.2.

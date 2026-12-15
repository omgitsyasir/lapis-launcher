# SearchApi

Catalog search through a metadata provider. Source: `src/lib/search-types.ts`; live: `tauri.ts`; mock: `mock-search.ts` (fixtures, no network). Mock search needs an enabled, approved extension providing a `metadata:<namespace>` key; the optional `provider` (since `0.4.0`) names a namespace from `listRegistry`, left out the first listed is used, and an unlisted one fails with `metadata.noProvider`.

### `searchGames`

- **Since**: `0.3.0`
- **Signature**: `searchGames(query: string, limit: number, provider?: string): Promise<SearchResult>`
- **Params**: `query`; `limit`; `provider` (optional metadata namespace).
- **Result**: `SearchResult` (`provider`, `candidates` with `inLibrary`).
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: metadata.noProvider, metadata.invalidQuery, metadata.failed. Mock: `metadata.noProvider`; `metadata.invalidQuery` for a blank query or one over 200 characters; `metadata.failed` for the query `fail`.
- **Events**: None.
- **Live**: [`search_games`](../commands/search.md#search_games) with `{ query, limit, provider }`
- **Mock**: 250 ms delay; fixture matches; limit clamped to 1..50.
- **Notes**: None.

### `discoverTags`

- **Since**: `0.3.0`
- **Signature**: `discoverTags(provider?: string): Promise<TagCatalog>`
- **Params**: `provider` (optional metadata namespace).
- **Result**: The tag catalog.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: metadata.noProvider. Mock: `metadata.noProvider`.
- **Events**: None.
- **Live**: [`discover_tags`](../commands/search.md#discover_tags) with `{ provider }`
- **Mock**: 150 ms delay; fixed `TAG_CATALOG`.
- **Notes**: None.

### `listByTag`

- **Since**: `0.3.0`
- **Signature**: `listByTag(tagId: string, limit: number, provider?: string): Promise<SearchResult>`
- **Params**: `tagId`; `limit`; `provider` (optional metadata namespace).
- **Result**: `SearchResult`.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: metadata.noProvider, metadata.invalidQuery. Mock: `metadata.invalidQuery` for an unknown tag.
- **Events**: None.
- **Live**: [`list_by_tag`](../commands/search.md#list_by_tag) with `{ tagId, limit, provider }`
- **Mock**: 250 ms delay; fixtures by tag.
- **Notes**: None.

### `addCatalogGame`

- **Since**: `0.3.0`
- **Signature**: `addCatalogGame(canonicalId: string, title: string): Promise<GameEntity>`
- **Params**: `canonicalId`; `title`.
- **Result**: The new `Catalog` game.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: library.invalidCanonicalId, game.exists. Mock: the same.
- **Events**: Mock: `gameStateChanged` (Catalog).
- **Live**: [`add_catalog_game`](../commands/game_record.md#add_catalog_game) with `{ canonicalId, title }`; result passed through withUrls (artwork paths become asset URLs via `convertFileSrc`)
- **Mock**: Builds a game from fixtures with a remote poster; no delay.
- **Notes**: None.

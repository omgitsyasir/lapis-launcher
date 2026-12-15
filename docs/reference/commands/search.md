# search commands

Searching the metadata provider's catalogue (namespace `steam`). TS types in `src/lib/search-types.ts`. Errors are the engine's `EngineError` (provider/network failures) or the engine's open failure.

### `search_games`

- **Since**: `0.3.0`
- **Params**: `query: String` (`query`), `limit: u32` (`limit`)
- **Result**: `SearchResult`.
- **Errors**: engine/provider errors; no code is added here.
- **Events**: none
- **Example**: `searchGames: (query, limit) => invoke('search_games', { query, limit })`
- **Notes**: Network call to the provider, always in namespace `steam`.

### `discover_tags`

- **Since**: `0.3.0`
- **Params**: none
- **Result**: `TagCatalog`.
- **Errors**: engine/provider errors.
- **Events**: none
- **Example**: `discoverTags: () => invoke('discover_tags')`
- **Notes**: Namespace `steam`.

### `list_by_tag`

- **Since**: `0.3.0`
- **Params**: `tag_id: String` (`tagId`), `limit: u32` (`limit`)
- **Result**: `SearchResult`.
- **Errors**: engine/provider errors.
- **Events**: none
- **Example**: `listByTag: (tagId, limit) => invoke('list_by_tag', { tagId, limit })`
- **Notes**: Namespace `steam`.

# search commands

Searching a metadata provider's catalogue. Since `0.4.0` each command takes an optional `provider` (a metadata namespace from `extension_registry`): the named provider if the registry lists it, else (none named) the first listed. No provider listed, or the named one absent, fails with `metadata.noProvider`. TS types in `src/lib/search-types.ts`. Errors are the engine's `EngineError` (provider/network failures) or the engine's open failure.

### `search_games`

- **Since**: `0.3.0`
- **Params**: `query: String` (`query`), `limit: u32` (`limit`), `provider: Option<String>` (`provider`, since `0.4.0`)
- **Result**: `SearchResult`.
- **Errors**: `metadata.noProvider` (see above); engine/provider errors.
- **Events**: none
- **Example**: `searchGames: (query, limit, provider) => invoke('search_games', { query, limit, provider: provider ?? null })`
- **Notes**: Network call to the resolved provider.

### `discover_tags`

- **Since**: `0.3.0`
- **Params**: `provider: Option<String>` (`provider`, since `0.4.0`)
- **Result**: `TagCatalog`.
- **Errors**: `metadata.noProvider`; engine/provider errors.
- **Events**: none
- **Example**: `discoverTags: (provider) => invoke('discover_tags', { provider: provider ?? null })`
- **Notes**: Provider resolved as above.

### `list_by_tag`

- **Since**: `0.3.0`
- **Params**: `tag_id: String` (`tagId`), `limit: u32` (`limit`), `provider: Option<String>` (`provider`, since `0.4.0`)
- **Result**: `SearchResult`.
- **Errors**: `metadata.noProvider`; engine/provider errors.
- **Events**: none
- **Example**: `listByTag: (tagId, limit, provider) => invoke('list_by_tag', { tagId, limit, provider: provider ?? null })`
- **Notes**: Provider resolved as above.

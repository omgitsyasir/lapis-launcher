// Search and discovery wire types, mirroring lapis-core dev (serde camelCase):
// lapis-extensions/src/search.rs and lapis-engine/src/search_dto.rs.

import type { GameEntity } from './types';

export interface CandidateArtwork {
  capsuleUrl?: string | null;
  coverUrl?: string | null;
  headerUrl?: string | null;
  heroUrl?: string | null;
}

export interface Candidate {
  canonicalId: string;
  title: string;
  releaseYear: number | null;
  tags: string[];
  artwork: CandidateArtwork;
  shortDescription: string | null;
  /** Id of the library game with this canonical id, if any. */
  inLibrary: string | null;
}

export interface SearchResult {
  provider: string;
  candidates: Candidate[];
}

export type TagKind = 'mood' | 'genre' | 'other';

export interface DiscoveredTag {
  id: string;
  name: string;
  gameCount: number | null;
  artUrls: string[];
}

export interface TagGroup {
  id: string;
  title: string;
  kind: TagKind;
  tags: DiscoveredTag[];
}

export interface TagCatalog {
  provider: string;
  groups: TagGroup[];
}

/**
 * `provider` is a metadata namespace from the registry; left out, the engine uses the first
 * one it lists. Engine errors:
 * metadata.noProvider, metadata.unsupported, metadata.invalidQuery, metadata.failed,
 * search.unavailable.
 */
export interface SearchApi {
  searchGames(query: string, limit: number, provider?: string): Promise<SearchResult>;
  discoverTags(provider?: string): Promise<TagCatalog>;
  listByTag(tagId: string, limit: number, provider?: string): Promise<SearchResult>;
  addCatalogGame(canonicalId: string, title: string): Promise<GameEntity>;
}

export const SEARCH_UNAVAILABLE = 'search.unavailable';

/** Codes that mean "no provider can answer", shown as an install hint. */
export const PROVIDER_MISSING = new Set(['metadata.noProvider', 'metadata.unsupported', SEARCH_UNAVAILABLE]);

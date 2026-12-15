// The mock's search: deterministic fixtures, no network. 'fail' as a query is a test hook.

import { hash, artFor } from '../mock/discover-art';
import { byTag, TAG_CATALOG } from '../mock/discover-tags';
import { ALL_KNOWN, SEARCH_FIXTURES, type Fixture } from '../mock/discover-fixtures';
import { mockRegistry } from '../mock/registry';
import { metadataNamespace, metadataNamespaces } from '../registry-logic';
import type { Candidate, SearchApi, SearchResult } from '../search-types';
import type { EngineEvent, EngineError, ExtensionsOverview, GameEntity } from '../types';

interface Deps {
  games: () => GameEntity[];
  emit: (event: EngineEvent) => void;
  overview: ExtensionsOverview;
}

const SEARCH_MS = 250;
const CATALOG_MS = 150;
const MAX_QUERY = 200;
const CANONICAL = /^[a-z0-9-]+:\S+$/i;

const fail = (code: string, message: string): never => {
  throw { code, message } satisfies EngineError;
};

const later = <T>(ms: number, work: () => T): Promise<T> =>
  new Promise((resolve, reject) =>
    setTimeout(() => {
      try {
        resolve(work());
      } catch (error) {
        reject(error);
      }
    }, ms),
  );

const squash = (text: string) => text.toLowerCase().replace(/[^a-z0-9]+/g, ' ').trim();

function find(query: string): Fixture[] {
  const key = squash(query);
  const exact = SEARCH_FIXTURES[key];
  if (exact) return exact;
  return ALL_KNOWN.filter((item) => squash(item.title).includes(key));
}

export function createMockSearch({ games, emit, overview }: Deps): SearchApi {
  // As the engine does: the named provider if listed, else the first; none listed is an error.
  // It answers with the providing extension's id, as the engine's results do.
  const needProvider = (provider?: string): string => {
    const reg = mockRegistry(overview);
    const ns = provider === undefined ? metadataNamespaces(reg)[0] : provider;
    const cap = reg.metadata.find((item) => metadataNamespace(item.key) === ns);
    return cap?.extensionId ?? fail('metadata.noProvider', 'No enabled extension provides that metadata.');
  };

  const result = (list: Fixture[], limit: number, provider: string): SearchResult => {
    const library = games();
    const candidates: Candidate[] = structuredClone(list.slice(0, Math.min(50, Math.max(1, limit)))).map(
      (item) => ({ ...item, inLibrary: library.find((g) => g.canonicalId === item.canonicalId)?.id ?? null }),
    );
    return { provider, candidates };
  };

  return {
    searchGames: (query, limit, provider) => {
      const namespace = needProvider(provider);
      const text = query.trim();
      if (!text || text.length > MAX_QUERY) {
        return Promise.reject({ code: 'metadata.invalidQuery', message: 'That search is not valid.' });
      }
      return later(SEARCH_MS, () => {
        if (text === 'fail') fail('metadata.failed', 'The metadata provider did not answer.');
        return result(find(text), limit, namespace);
      });
    },
    discoverTags: (provider) => {
      const namespace = needProvider(provider);
      return later(CATALOG_MS, () => ({ ...structuredClone(TAG_CATALOG), provider: namespace }));
    },
    listByTag: (tagId, limit, provider) => {
      const namespace = needProvider(provider);
      return later(SEARCH_MS, () => {
        const list = byTag(tagId) ?? fail('metadata.invalidQuery', 'Unknown tag.');
        return result(list, limit, namespace);
      });
    },
    addCatalogGame: async (canonicalId, title) => {
      if (!CANONICAL.test(canonicalId)) fail('library.invalidCanonicalId', 'That id is not valid.');
      const all = games();
      if (all.some((item) => item.canonicalId === canonicalId)) fail('game.exists', 'Already in your library.');
      const known = ALL_KNOWN.find((item) => item.canonicalId === canonicalId);
      const url = artFor(canonicalId).coverUrl ?? null;
      const entity: GameEntity = {
        id: `catalog-${hash(canonicalId).toString(16)}`,
        canonicalId,
        title,
        state: 'Catalog',
        stateDetail: null,
        installDir: null,
        installOrigin: 'Adopted',
        installSizeBytes: null,
        metadata: {
          description: known?.shortDescription ?? null,
          shortDescription: known?.shortDescription ?? null,
          developers: [],
          genres: known?.tags.slice(0, 2) ?? [],
        },
        overlay: { layers: [] },
        artwork: { images: [{ kind: 'Poster', localPath: null, remoteUrl: url, sortOrder: 0 }] },
        playtime: { devices: {} },
        capabilities: { canPlay: false, canUninstall: true, canConfigureOverlay: false, setup: 'notInstalled' },
      };
      all.push(entity);
      emit({ type: 'gameStateChanged', gameId: entity.id, state: 'Catalog' });
      return structuredClone(entity);
    },
  };
}

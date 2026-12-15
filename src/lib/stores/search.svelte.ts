import { api, toEngineError } from '../api';
import { parseRecent, pushRecent, removeRecent } from '../search-logic';
import type { Candidate, DiscoveredTag, SearchResult, TagCatalog } from '../search-types';
import type { EngineError } from '../types';
import { libraryEdit } from './library-edit.svelte';
import { library } from './library.svelte';
import { providers } from './providers.svelte';
import { toasts } from './toasts.svelte';

export type Status = 'idle' | 'loading' | 'done' | 'error';

const KEY = 'lapis.search.v1';
const DEBOUNCE_MS = 300;

function load(): { recent: string[]; hideInstalled: boolean } {
  try {
    const raw: unknown = JSON.parse(localStorage.getItem(KEY) ?? 'null');
    const saved = (raw ?? {}) as { recent?: unknown; hideInstalled?: unknown };
    return { recent: parseRecent(saved.recent), hideInstalled: saved.hideInstalled === true };
  } catch {
    return { recent: [], hideInstalled: false };
  }
}

class SearchStore {
  #timer: ReturnType<typeof setTimeout> | undefined;
  #turn = 0;
  #tagTurn = 0;

  query = $state('');
  hideInstalled = $state(load().hideInstalled);
  recent = $state<string[]>(load().recent);
  results = $state<SearchResult | null>(null);
  status = $state<Status>('idle');
  error = $state<EngineError | null>(null);
  catalog = $state<TagCatalog | null>(null);
  catalogError = $state<EngineError | null>(null);
  tag = $state<DiscoveredTag | null>(null);
  tagResult = $state<SearchResult | null>(null);
  tagStatus = $state<Status>('idle');
  tagError = $state<EngineError | null>(null);
  preview = $state<Candidate | null>(null);
  adding = $state<string[]>([]);
  addError = $state<string | null>(null);

  #save(): void {
    try {
      localStorage.setItem(KEY, JSON.stringify({ recent: this.recent, hideInstalled: this.hideInstalled }));
    } catch {
      // Storage can be full or blocked; the page still works without it.
    }
  }

  setHideInstalled(on: boolean): void {
    this.hideInstalled = on;
    this.#save();
  }

  setQuery(query: string): void {
    this.query = query;
    clearTimeout(this.#timer);
    this.#turn += 1;
    if (!query.trim()) {
      this.results = null;
      this.error = null;
      this.status = 'idle';
      return;
    }
    this.status = 'loading';
    this.#timer = setTimeout(() => void this.#run(query), DEBOUNCE_MS);
  }

  /** Runs the current query again at once (the Retry button). */
  retry(): void {
    clearTimeout(this.#timer);
    this.#turn += 1;
    if (this.query.trim()) {
      this.status = 'loading';
      void this.#run(this.query);
    }
  }

  async #run(query: string): Promise<void> {
    const turn = ++this.#turn;
    this.error = null;
    try {
      const found = await api.searchGames(query, 20, providers.chosen ?? undefined);
      // An older answer, or one for a query no longer typed, is dropped.
      if (turn !== this.#turn || query !== this.query) return;
      this.results = found;
      this.status = 'done';
    } catch (caught) {
      if (turn !== this.#turn || query !== this.query) return;
      this.results = null;
      this.error = toEngineError(caught);
      this.status = 'error';
    }
  }

  commit(): void {
    this.recent = pushRecent(this.recent, this.query);
    this.#save();
  }

  removeRecent(query: string): void {
    this.recent = removeRecent(this.recent, query);
    this.#save();
  }

  clearRecent(): void {
    this.recent = [];
    this.#save();
  }

  /** The provider changed: what was found is from the old one, so ask the new one. */
  providerChanged(): void {
    this.catalog = null;
    this.catalogError = null;
    void this.loadCatalog();
    if (this.tag) void this.openTag(this.tag);
    this.retry();
  }

  async loadCatalog(): Promise<void> {
    if (this.catalog) return;
    this.catalogError = null;
    try {
      this.catalog = await api.discoverTags(providers.chosen ?? undefined);
    } catch (caught) {
      this.catalogError = toEngineError(caught);
    }
  }

  async openTag(tag: DiscoveredTag): Promise<void> {
    const turn = ++this.#tagTurn;
    this.tag = tag;
    this.tagResult = null;
    this.tagError = null;
    this.tagStatus = 'loading';
    try {
      const found = await api.listByTag(tag.id, 24, providers.chosen ?? undefined);
      if (turn !== this.#tagTurn) return;
      this.tagResult = found;
      this.tagStatus = 'done';
    } catch (caught) {
      if (turn !== this.#tagTurn) return;
      this.tagError = toEngineError(caught);
      this.tagStatus = 'error';
    }
  }

  closeTag(): void {
    this.#tagTurn += 1;
    this.tag = null;
    this.tagResult = null;
    this.tagStatus = 'idle';
  }

  openPreview(candidate: Candidate): void {
    this.addError = null;
    this.preview = candidate;
  }

  /** Adds a catalog game, then fills its details from the provider in the background. */
  async add(candidate: Candidate): Promise<void> {
    if (this.adding.includes(candidate.canonicalId)) return;
    this.adding = [...this.adding, candidate.canonicalId];
    this.addError = null;
    try {
      const game = await api.addCatalogGame(candidate.canonicalId, candidate.title);
      await library.refresh(game.id);
      void libraryEdit.startRefresh(game.id, false);
      for (const list of [this.results, this.tagResult]) {
        list?.candidates.forEach((item) => {
          if (item.canonicalId === candidate.canonicalId) item.inLibrary = game.id;
        });
      }
      if (this.preview?.canonicalId === candidate.canonicalId) this.preview = { ...this.preview, inLibrary: game.id };
    } catch (caught) {
      const error = toEngineError(caught);
      this.addError = error.message;
      toasts.push(`Could not add ${candidate.title}: ${error.message}`, 'error');
    } finally {
      this.adding = this.adding.filter((id) => id !== candidate.canonicalId);
    }
  }
}

export const search = new SearchStore();

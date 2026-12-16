// Unsaved changes in a tab: each editor registers a part, the tab shows one SaveBar while any
// part is dirty. See `tab-drafts-logic.ts` for the rules.

import { getContext, setContext, untrack } from 'svelte';
import {
  createKeptDrafts, discardAll, reconcile, saveAll, saveRefusal, type DraftPart,
} from './tab-drafts-logic';

export type { DraftPart } from './tab-drafts-logic';

export const keptDrafts = createKeptDrafts();

export class TabDrafts {
  readonly #gameId: () => string;
  #parts = $state.raw<DraftPart[]>([]);
  busy = $state(false);

  constructor(gameId: () => string) {
    this.#gameId = gameId;
  }

  get dirty(): boolean {
    return this.#parts.some((part) => part.dirty);
  }

  get blocked(): boolean {
    return this.#parts.some((part) => part.dirty && part.blocked);
  }

  /** Adds a part; the returned function removes it (return it from an `$effect`). */
  register(part: DraftPart): () => void {
    untrack(() => (this.#parts = [...this.#parts, part]));
    return () => untrack(() => (this.#parts = this.#parts.filter((item) => item !== part)));
  }

  async save(): Promise<void> {
    if (this.busy || saveRefusal(this.#parts, this.#gameId()) !== null) return;
    this.busy = true;
    try {
      await saveAll(this.#parts, this.#gameId());
    } finally {
      this.busy = false;
    }
  }

  discard(): void {
    discardAll(this.#parts);
  }
}

const KEY = Symbol('tab-drafts');

/** Called by the tab; its editors find the registry with `useDrafts`. */
export function provideDrafts(gameId: () => string): TabDrafts {
  const drafts = new TabDrafts(gameId);
  setContext(KEY, drafts);
  return drafts;
}

/** The registry of the tab around this editor; undefined when there is none (embedded). */
export const useDrafts = (): TabDrafts | undefined => getContext<TabDrafts | undefined>(KEY);

/** What an editor last saw stored, to tell whether its value is dirty, and the kept draft. */
export class DraftBaseline<T> {
  #gameId = '';
  #stored = $state<string | null>(null);
  readonly part: string;

  constructor(part: string) {
    this.part = part;
  }

  /** The game the value was last read for ('' before the first read). */
  get gameId(): string {
    return this.#gameId;
  }

  isDirty(value: T): boolean {
    return this.#stored !== null && JSON.stringify(value) !== this.#stored;
  }

  /** The value to show after reading `stored` for `gameId`; `current` is what is shown now. */
  read(gameId: string, stored: T, current: T): T {
    const sameGame = gameId === this.#gameId;
    const dirty = untrack(() => this.isDirty(current));
    if (!sameGame && this.#gameId !== '' && dirty) keptDrafts.keep(this.#gameId, this.part, current);
    this.#gameId = gameId;
    this.#stored = JSON.stringify(stored);
    return reconcile({
      sameGame, dirty, current, stored,
      kept: sameGame ? undefined : keptDrafts.take<T>(gameId, this.part),
    });
  }

  /** The value was saved: it is the stored one now. */
  saved(value: T): void {
    this.#stored = JSON.stringify(value);
    keptDrafts.drop(this.#gameId, this.part);
  }

  /** The stored value, to put back on Discard. */
  stored(): T {
    return JSON.parse(this.#stored ?? 'null') as T;
  }

  /** The editor goes away: an unsaved value is kept for when it comes back. */
  leave(current: T): void {
    if (this.#gameId !== '' && this.isDirty(current)) keptDrafts.keep(this.#gameId, this.part, current);
  }
}

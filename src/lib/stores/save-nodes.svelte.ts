import { SvelteMap } from 'svelte/reactivity';
import { api, toEngineError } from '../api';
import { fetchFraction } from '../save-history-logic';
import { shortId } from '../format';
import type { SaveNode } from '../sync-types';
import type { EngineError, EngineEvent } from '../types';
import { activity } from './activity.svelte';
import { library } from './library.svelte';
import { saves } from './saves.svelte';

const keyOf = (gameId: string, saveId: string) => `${gameId}:${saveId}`;

/** A game's save history across devices (`saveNodes`), and the fetches of saves that are still
 *  on another device. Read when a game's Saves tab opens, then kept in step by events. */
class SaveNodesStore {
  #nodes = new SvelteMap<string, SaveNode[]>();
  /** Fetches under way, by `gameId:saveId`: 0..1. */
  progress = new SvelteMap<string, number>();
  /** Why the last fetch of a game failed. */
  errors = new SvelteMap<string, EngineError>();
  /** Why the history of a game could not be read. */
  readErrors = new SvelteMap<string, EngineError>();
  #turns = new Map<string, number>();

  of(gameId: string): SaveNode[] {
    return this.#nodes.get(gameId) ?? [];
  }

  fetching(gameId: string, saveId: string): number | null {
    return this.progress.get(keyOf(gameId, saveId)) ?? null;
  }

  async read(gameId: string): Promise<void> {
    const turn = (this.#turns.get(gameId) ?? 0) + 1;
    this.#turns.set(gameId, turn);
    try {
      const nodes = await api.saveNodes(gameId);
      if (this.#turns.get(gameId) !== turn) return;
      this.#nodes.set(gameId, nodes);
      this.readErrors.delete(gameId);
    } catch (caught) {
      if (this.#turns.get(gameId) === turn) this.readErrors.set(gameId, toEngineError(caught));
    }
  }

  /** Reads again a game that was read before; nobody has asked for the others. */
  reload(gameId: string): void {
    if (this.#nodes.has(gameId) || this.readErrors.has(gameId)) void this.read(gameId);
  }

  reloadAll(): void {
    for (const gameId of new Set([...this.#nodes.keys(), ...this.readErrors.keys()])) void this.read(gameId);
  }

  /** Makes a node's files local; true when they are. The error stays in `errors`. */
  async fetch(gameId: string, saveId: string): Promise<boolean> {
    const key = keyOf(gameId, saveId);
    if (this.progress.has(key)) return false;
    this.progress.set(key, 0);
    this.errors.delete(gameId);
    try {
      await api.fetchSave(gameId, saveId);
      activity.add('info', 'saves', `${library.title(gameId)}: fetched ${shortId(saveId)}`);
      await this.read(gameId);
      return true;
    } catch (caught) {
      this.errors.set(gameId, toEngineError(caught));
      return false;
    } finally {
      this.progress.delete(key);
    }
  }

  /** Restores a node; one that is on another device is fetched first. */
  async restore(gameId: string, node: SaveNode): Promise<void> {
    if (!node.blobsLocal && !(await this.fetch(gameId, node.saveId))) return;
    await saves.restore(gameId, node.saveId);
    await this.read(gameId);
  }

  /** The engine's progress for a fetch this window started. */
  progressed(event: Extract<EngineEvent, { type: 'saveFetchProgress' }>): void {
    const key = keyOf(event.gameId, event.saveId);
    if (this.progress.has(key)) this.progress.set(key, fetchFraction(event.bytesDone, event.bytesTotal));
  }
}

export const saveNodes = new SaveNodesStore();

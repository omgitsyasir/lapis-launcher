import { SvelteMap } from 'svelte/reactivity';
import { api, isPreviewData, toEngineError } from '../api';
import { toGameView, type GameView } from '../game';
import { launchRequest } from '../launch-request';
import { noticeText } from '../status';
import type { EngineError, GameEntity, PlaytimeDay } from '../types';
import { activity } from './activity.svelte';

export type Pending =
  | 'launching' | 'stopping' | 'suspending' | 'resuming' | 'backingUp' | 'restoring' | 'uninstalling';

/** What the last action on a game had to say. */
export interface Feedback {
  error: EngineError | null;
  notices: string[];
}

class LibraryStore {
  #games = $state<GameView[]>([]);
  /** Bumped on every read of one game, so an older answer is dropped. */
  #turns = new Map<string, number>();

  pending = new SvelteMap<string, Pending>();
  feedback = new SvelteMap<string, Feedback>();
  days = $state<PlaytimeDay[] | null>(null);
  loaded = $state(false);
  error = $state<EngineError | null>(null);
  isPreviewData = isPreviewData;

  // While saves are copied the engine can still report `Running`; the game is not.
  games = $derived(
    this.#games.map((game) => {
      const busy = this.pending.get(game.id);
      const live = game.state === 'Running' || game.state === 'Suspended';
      const held = live && (busy === 'backingUp' || busy === 'restoring');
      return held ? { ...game, state: 'Installed' as const } : game;
    }),
  );
  running = $derived(this.games.find(({ state }) => state === 'Running' || state === 'Suspended'));
  installedCount = $derived(
    this.games.filter(({ state }) => ['Installed', 'Running', 'Suspended'].includes(state)).length,
  );
  totalMinutes = $derived(this.games.reduce((sum, game) => sum + game.playtimeMinutes, 0));

  find(id: string): GameView | undefined {
    return this.games.find((game) => game.id === id);
  }

  title(id: string | null): string {
    return (id && this.find(id)?.title) || 'Unknown game';
  }

  async readAll(): Promise<void> {
    const before = new Map(this.#turns);
    const [games, days] = await Promise.all([api.listGames(), api.playtimeDays().catch(() => null)]);
    // A game read on its own meanwhile is newer than this list.
    const moved = (id: string) => this.#turns.get(id) !== before.get(id);
    this.#games = [
      ...games.filter((game) => !moved(game.id)).map(toGameView),
      ...this.#games.filter((game) => moved(game.id)),
    ];
    this.days = days;
  }

  /** The past year of playtime of one device (`null` is every device: `days`); `null` when unread. */
  daysFor(deviceId: string | null): Promise<PlaytimeDay[] | null> {
    if (deviceId === null) return Promise.resolve(this.days);
    return api.playtimeDays(deviceId).catch(() => null);
  }

  async refresh(id: string): Promise<void> {
    const turn = this.#bump(id);
    try {
      const game = await api.getGame(id);
      if (this.#turns.get(id) === turn) this.#put(id, game);
    } catch (error) {
      activity.add('error', 'library', `Could not read a game: ${toEngineError(error).message}`);
    }
  }

  remove(id: string): void {
    this.#bump(id);
    this.#put(id, null);
  }

  #bump(id: string): number {
    const turn = (this.#turns.get(id) ?? 0) + 1;
    this.#turns.set(id, turn);
    return turn;
  }

  #put(id: string, game: GameEntity | null): void {
    const index = this.#games.findIndex((item) => item.id === id);
    if (game === null) {
      if (index >= 0) this.#games.splice(index, 1);
    } else if (index >= 0) {
      this.#games[index] = toGameView(game);
    } else {
      this.#games.push(toGameView(game));
    }
  }

  /** Runs one action on a game, holding its buttons, then reads the game again. */
  async act(id: string, kind: Pending, work: () => Promise<string[]>): Promise<void> {
    if (this.pending.has(id)) return;
    this.pending.set(id, kind);
    this.feedback.delete(id);
    let error: EngineError | null = null;
    let notices: string[] = [];
    const source = ['backingUp', 'restoring'].includes(kind) ? 'saves' : 'launch';
    try {
      notices = await work();
    } catch (caught) {
      error = toEngineError(caught);
      notices = (error.notices ?? []).map(noticeText);
      activity.add('error', source, `${this.title(id)}: ${error.message} (${error.code})`);
    } finally {
      for (const notice of notices) activity.add('warn', source, `${this.title(id)}: ${notice}`);
      this.feedback.set(id, { error, notices });
      // The engine can leave `Running` behind with no event to correct it.
      await this.refresh(id);
      this.pending.delete(id);
    }
  }

  /** `attributes` are run key/values for services, such as `{ private: 'true' }`; sent only when set. */
  launch(id: string, action?: string, attributes?: Record<string, string>): Promise<void> {
    return this.act(id, 'launching', async () => {
      const result = await api.launchGame(launchRequest(id, action, attributes));
      return result.notices.map(noticeText);
    });
  }

  suspend(id: string): Promise<void> {
    return this.act(id, 'suspending', async () => {
      await api.suspendGame(id);
      return [];
    });
  }

  resume(id: string): Promise<void> {
    return this.act(id, 'resuming', async () => {
      await api.resumeGame(id);
      return [];
    });
  }

  stop(id: string): Promise<void> {
    return this.act(id, 'stopping', async () => {
      await api.stopGame(id);
      return [];
    });
  }
}

export const library = new LibraryStore();

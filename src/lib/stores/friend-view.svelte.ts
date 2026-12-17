import { api, toEngineError } from '../api';
import { compareStats } from '../friend-compare';
import type { StatsDoc } from '../profile-types';
import type { EngineError } from '../types';
import { friends } from './friends.svelte';
import { library } from './library.svelte';

export type FriendProfileTab = 'profile' | 'compare';

/** The friend whose profile dialog is open, and what the Compare tab needs of me. */
class FriendViewStore {
  target = $state<string | null>(null);
  tab = $state<FriendProfileTab>('profile');
  myStats = $state<StatsDoc | undefined>(undefined);
  statsLoaded = $state(false);
  statsError = $state<EngineError | null>(null);
  #turn = 0;

  row = $derived(this.target ? (friends.rows.find((item) => item.userId === this.target) ?? null) : null);

  compare = $derived.by(() => {
    if (!this.target || !this.statsLoaded) return null;
    const owned = new Set(library.games.map((game) => game.canonicalId));
    const titles = new Map(library.games.map((game) => [game.canonicalId, game.title]));
    return compareStats(this.myStats, friends.docs.get(this.target)?.stats, owned, titles);
  });

  open(userId: string, tab: FriendProfileTab = 'profile'): void {
    this.target = userId;
    this.tab = tab;
    this.myStats = undefined;
    this.statsLoaded = false;
    this.statsError = null;
    const turn = ++this.#turn;
    api.myDocuments().then(
      (docs) => {
        if (turn !== this.#turn) return;
        this.myStats = docs.stats;
        this.statsLoaded = true;
      },
      (caught: unknown) => {
        if (turn !== this.#turn) return;
        this.statsError = toEngineError(caught);
        this.statsLoaded = true;
      },
    );
  }

  close(): void {
    this.#turn++;
    this.target = null;
    this.myStats = undefined;
    this.statsLoaded = false;
    this.statsError = null;
  }
}

export const friendView = new FriendViewStore();

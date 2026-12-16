import type { FriendsTab } from '../friends-logic';
import { prefs } from './prefs.svelte';

export type Section = 'recent' | 'all' | 'installed';

export type View =
  | { kind: 'library'; section: Section }
  | { kind: 'game'; id: string }
  | { kind: 'saves' }
  | { kind: 'stats' }
  | { kind: 'extensions' }
  | { kind: 'friends' }
  | { kind: 'search' };

export type DrawerTab = 'transfers' | 'saves' | 'logs';
export type Filter = 'any' | 'installed' | 'not_installed' | 'attention' | 'favorites';
export type Sort = 'default' | 'title' | 'playtime' | 'recent';

/** The drawer's default when the user has not chosen. */
export const drawerFitsWindow = (): boolean => window.innerWidth >= 1200;

class UiStore {
  #history = $state<View[]>([{ kind: 'library', section: prefs.values.startPage }]);
  #index = $state(0);

  search = $state('');
  filter = $state<Filter>('any');
  sort = $state<Sort>('default');
  showHidden = $state(false);
  drawerOpen = $state(prefs.values.drawerOnStartup ?? drawerFitsWindow());
  drawerTab = $state<DrawerTab>('transfers');
  settingsOpen = $state(false);
  /** The tab the Friends page shows; it survives leaving and coming back. */
  friendsTab = $state<FriendsTab>('friends');
  searchFocus = $state(0);

  view = $derived(this.#history[this.#index]!);
  canBack = $derived(this.#index > 0);
  canForward = $derived(this.#index < this.#history.length - 1);

  go(view: View): void {
    if (JSON.stringify(view) === JSON.stringify(this.view)) return;
    this.#history = [...this.#history.slice(0, this.#index + 1), view];
    this.#index = this.#history.length - 1;
  }

  back(): void {
    if (this.canBack) this.#index -= 1;
  }

  forward(): void {
    if (this.canForward) this.#index += 1;
  }

  /** Bumps searchFocus even when already on Search so Ctrl+K refocuses the input. */
  openSearch(): void {
    this.settingsOpen = false;
    this.go({ kind: 'search' });
    this.searchFocus += 1;
  }

  openDrawer(tab: DrawerTab): void {
    this.drawerTab = tab;
    this.drawerOpen = true;
  }
}

export const ui = new UiStore();

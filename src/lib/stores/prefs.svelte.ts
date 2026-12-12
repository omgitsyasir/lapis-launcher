import type { Section } from './ui.svelte';

export interface Prefs {
  startPage: Section;
  /** `null` keeps the window-width rule. */
  drawerOnStartup: boolean | null;
  showHiddenAchievements: boolean;
  onlineTrailers: boolean;
}

const KEY = 'lapis.prefs.v1';
const SECTIONS: readonly Section[] = ['all', 'recent', 'installed'];

function defaults(): Prefs {
  return {
    startPage: 'all',
    drawerOnStartup: null,
    showHiddenAchievements: false,
    onlineTrailers: true,
  };
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null;
}

const flag = <T>(value: unknown, fallback: T): boolean | T =>
  typeof value === 'boolean' ? value : fallback;

function load(): Prefs {
  const base = defaults();
  try {
    const raw: unknown = JSON.parse(localStorage.getItem(KEY) ?? 'null');
    if (!isRecord(raw)) return base;
    return {
      startPage: SECTIONS.find((section) => section === raw.startPage) ?? base.startPage,
      drawerOnStartup: flag(raw.drawerOnStartup, base.drawerOnStartup),
      showHiddenAchievements: flag(raw.showHiddenAchievements, base.showHiddenAchievements),
      onlineTrailers: flag(raw.onlineTrailers, base.onlineTrailers),
    };
  } catch {
    return base;
  }
}

class PrefsStore {
  values = $state<Prefs>(load());

  set<K extends keyof Prefs>(key: K, value: Prefs[K]): void {
    this.values[key] = value;
    try {
      localStorage.setItem(KEY, JSON.stringify(this.values));
    } catch {
      // Storage can be full or blocked; the session keeps working without it.
    }
  }
}

export const prefs = new PrefsStore();

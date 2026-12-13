import { SvelteMap } from 'svelte/reactivity';
import { noticeText } from '../status';
import type { ExitSummary } from '../types';
import { shortId } from '../format';
import { activity } from './activity.svelte';
import { library } from './library.svelte';

export interface Session {
  summary: ExitSummary;
  exitedAt: string;
  /** The overlay layers that were on the game while it ran. */
  layers: string[];
}

const playedText = (seconds: number) =>
  seconds < 60 ? `${seconds}s` : `${Math.floor(seconds / 60)} min`;

/** What the last run of each game was like, and the overlays it had. */
class SessionStore {
  last = new SvelteMap<string, Session>();
  #layers = new Map<string, string[]>();

  /** The game has started and has been read again: remember which overlays it has on. */
  started(gameId: string): void {
    const layers = library.find(gameId)?.overlays ?? [];
    this.#layers.set(gameId, layers);
    if (layers.length) {
      activity.add('info', 'launch', `${library.title(gameId)}: emulator applied (${layers.join(', ')})`);
    }
  }

  exited(gameId: string, summary: ExitSummary): void {
    const title = library.title(gameId);
    const layers = this.#layers.get(gameId) ?? [];
    this.#layers.delete(gameId);
    this.last.set(gameId, { summary, exitedAt: new Date().toISOString(), layers });
    const code = summary.exitCode === null ? '' : ` with code ${summary.exitCode}`;
    activity.add('info', 'launch', `${title} exited${code} after ${playedText(summary.playedSeconds)}`);
    const saved = summary.saveId ? `Save snapshot taken ${shortId(summary.saveId)}` : 'No save snapshot';
    activity.add('info', 'saves', `${title}: ${saved}`);
    if (layers.length) activity.add('info', 'launch', `${title}: emulator removed`);
    for (const notice of summary.notices) {
      activity.add('warn', 'launch', `${title}: ${noticeText(notice)}`);
    }
    for (const error of summary.errors) activity.add('error', 'launch', `${title}: ${error}`);
  }

  dismiss(gameId: string): void {
    this.last.delete(gameId);
  }
}

export const sessions = new SessionStore();

// The pure part of the unsaved-changes registry used by the Saves & Launch tab: saving every
// dirty part in order, discarding them, and keeping drafts while the tab is not on screen.

import type { LaunchAction } from './edit-types';

/** One editor with changes that are not saved yet. */
export interface DraftPart {
  /** The game this part's value was read for; a part never saves into another game. */
  readonly gameId: string;
  readonly dirty: boolean;
  /** The part cannot be saved right now (the game is running); the bar says so. */
  readonly blocked: boolean;
  /** Saves the part; false when it was refused (the part shows why itself). */
  save: () => Promise<boolean>;
  discard: () => void;
}

/** Why nothing can be saved now, or null: a dirty part is blocked (the game runs) or was read
 *  for another game than `gameId`. Checked before anything is sent, so nothing is half saved. */
export function saveRefusal(parts: readonly DraftPart[], gameId: string): 'blocked' | 'otherGame' | null {
  const dirty = parts.filter((item) => item.dirty);
  if (dirty.some((item) => item.gameId !== gameId)) return 'otherGame';
  return dirty.some((item) => item.blocked) ? 'blocked' : null;
}

/** Saves every dirty part in registration order and stops at the first one that fails, so its
 *  problem stays on screen with the bar. Parts saved before it stay saved. Refuses outright
 *  (false, nothing saved) while `saveRefusal` says so. */
export async function saveAll(parts: readonly DraftPart[], gameId: string): Promise<boolean> {
  if (saveRefusal(parts, gameId) !== null) return false;
  for (const part of parts.filter((item) => item.dirty)) {
    let ok = false;
    try {
      ok = await part.save();
    } catch {
      ok = false;
    }
    if (!ok) return false;
  }
  return true;
}

export function discardAll(parts: readonly DraftPart[]): void {
  for (const part of parts.filter((item) => item.dirty)) part.discard();
}

/** What an editor shows after reading the stored value. A game's first read shows its kept
 *  draft if there is one; a later read of the same game keeps what is being edited. */
export function reconcile<T>(read: {
  sameGame: boolean;
  dirty: boolean;
  current: T;
  stored: T;
  kept: T | undefined;
}): T {
  if (read.sameGame) return read.dirty ? read.current : read.stored;
  return read.kept ?? read.stored;
}

/** Drafts that outlive their editor: leaving the tab or the game keeps them, and they are back
 *  (with the bar) on return. Per game and part, for this session only. */
export function createKeptDrafts() {
  const kept = new Map<string, string>();
  const at = (gameId: string, part: string) => `${gameId}\u0000${part}`;
  return {
    keep(gameId: string, part: string, value: unknown): void {
      kept.set(at(gameId, part), JSON.stringify(value));
    },
    take<T>(gameId: string, part: string): T | undefined {
      const found = kept.get(at(gameId, part));
      kept.delete(at(gameId, part));
      return found === undefined ? undefined : (JSON.parse(found) as T);
    },
    drop(gameId: string, part: string): void {
      kept.delete(at(gameId, part));
    },
    has: (gameId: string, part: string): boolean => kept.has(at(gameId, part)),
  };
}

/** A stored action as its editor shows it. The kind selector fills in `game` when the stored
 *  action has none, so the stored baseline has to carry that default too; otherwise opening
 *  the editor alone would make the part look edited. */
export function withActionDefaults(actions: readonly LaunchAction[]): LaunchAction[] {
  return actions.map((action) => ({ ...action, kind: action.kind ?? 'game' }));
}

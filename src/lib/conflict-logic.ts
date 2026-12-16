// The save conflict dialog's data: which side is newer, how a side reads, and the order the
// conflicts of one game are stepped through.

import { formatBytes } from './format.ts';
import { relativeTime } from './cloud-status.ts';
import type { ConflictChoice, ConflictSide, SyncConflict } from './sync-types.ts';

export interface SideView {
  side: ConflictSide['side'];
  /** "This device", or the other device's name. */
  title: string;
  relative: string;
  /** The exact time, for the tooltip. */
  absolute: string;
  playtime: string | null;
  size: string;
  newer: boolean;
}

const sideOf = (conflict: SyncConflict, side: ConflictSide['side']) =>
  conflict.sides.find((item) => item.side === side);

const time = (iso: string): number => {
  const parsed = Date.parse(iso);
  return Number.isNaN(parsed) ? 0 : parsed;
};

/** Oldest detection first, so a game's conflicts are resolved in the order they arose. */
export function stepOrder(conflicts: readonly SyncConflict[]): SyncConflict[] {
  return [...conflicts].sort((a, b) => time(a.detectedAt) - time(b.detectedAt) || a.id.localeCompare(b.id));
}

/** The side saved last; null on a tie or when a side is missing. */
export function newerSide(conflict: SyncConflict): ConflictSide['side'] | null {
  const local = sideOf(conflict, 'local');
  const remote = sideOf(conflict, 'remote');
  if (!local || !remote) return null;
  const [a, b] = [time(local.savedAt), time(remote.savedAt)];
  if (a === b) return null;
  return a > b ? 'local' : 'remote';
}

/** The other device's name, as the buttons and the explanation say it. */
export function otherName(conflict: SyncConflict): string {
  return sideOf(conflict, 'remote')?.deviceName?.trim() || 'the other device';
}

export function playtimeText(seconds: number | null): string | null {
  if (seconds === null || seconds < 0) return null;
  const minutes = Math.floor(seconds / 60);
  return minutes < 60 ? `${minutes}m` : `${Math.floor(minutes / 60)}h ${String(minutes % 60).padStart(2, '0')}m`;
}

function absoluteTime(iso: string): string {
  return Number.isNaN(Date.parse(iso)) ? iso : new Date(iso).toLocaleString('en-GB');
}

export function describeSide(side: ConflictSide, newer: boolean, now: number): SideView {
  const valid = !Number.isNaN(Date.parse(side.savedAt));
  return {
    side: side.side,
    title: side.side === 'local' ? 'This device' : side.deviceName?.trim() || 'Another device',
    relative: valid ? relativeTime(side.savedAt, now) : 'Unknown time',
    absolute: absoluteTime(side.savedAt),
    playtime: playtimeText(side.playtimeSeconds),
    size: formatBytes(side.sizeBytes),
    newer,
  };
}

/** Both sides, this device first, each marked when it is the newer one. */
export function sideViews(conflict: SyncConflict, now: number): SideView[] {
  const newer = newerSide(conflict);
  return (['local', 'remote'] as const).flatMap((name) => {
    const found = sideOf(conflict, name);
    return found ? [describeSide(found, newer === name, now)] : [];
  });
}

export interface ChoiceInfo {
  choice: ConflictChoice;
  label: string;
}

/** The three buttons, in footer order: the two keeps, then keep both. */
export function choices(conflict: SyncConflict): ChoiceInfo[] {
  return [
    { choice: 'keepLocal', label: "Keep this device's" },
    { choice: 'keepRemote', label: `Keep ${otherName(conflict)}'s` },
    { choice: 'keepBoth', label: 'Keep both' },
  ];
}

/** What the choices mean (core keepBoth: this device's saves stay in use, and the other head gets a
 *  name in Save history). No choice deletes a save: every one stays in Save history. */
export function choicesNote(conflict: SyncConflict): string {
  return `The save you don't pick stays in Save history, so you can restore it later. Keep both plays on `
    + `with this device's and names ${otherName(conflict)}'s there, so it is easy to find.`;
}

/** "1 of 2", or null when there is one conflict. */
export function stepLabel(index: number, total: number): string | null {
  return total > 1 ? `${index + 1} of ${total}` : null;
}

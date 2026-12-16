import type { GameSync } from './sync-types.ts';

/** `off`: no remote carries saves. `notSynced`: one does, but this game has not gone through it. */
export type CloudState = {
  kind: 'synced' | 'syncing' | 'pending' | 'conflict' | 'notSynced' | 'off';
  at?: string;
};

export interface CloudInput {
  /** The game has an open save conflict (from `listConflicts`). */
  conflict: boolean;
  /** `GameEntity.sync`. */
  sync?: GameSync | null;
  /** At least one remote carries the saves dataset. */
  carriesSaves: boolean;
}

const validTime = (at: string | undefined): at is string => !!at && !Number.isNaN(Date.parse(at));

/** conflict > syncing > pending > synced > notSynced; `off` when no remote carries saves. */
export function cloudState({ conflict, sync, carriesSaves }: CloudInput): CloudState {
  if (conflict || sync?.state === 'conflict') return { kind: 'conflict' };
  if (!carriesSaves) return { kind: 'off' };
  switch (sync?.state) {
    case 'syncing':
      return { kind: 'syncing' };
    case 'pending':
      return { kind: 'pending' };
    case 'synced':
      // A missing or unparsable time degrades to plain "Synced".
      return validTime(sync.lastSyncedAt) ? { kind: 'synced', at: sync.lastSyncedAt } : { kind: 'synced' };
    default:
      return { kind: 'notSynced' };
  }
}

const MINUTE = 60_000;

/** "just now", "4 min ago", "3 h ago", "2 d ago"; older dates are left to the caller. */
export function relativeTime(iso: string, now: number): string {
  const ms = Math.max(0, now - Date.parse(iso));
  if (ms < MINUTE) return 'just now';
  const minutes = Math.floor(ms / MINUTE);
  if (minutes < 60) return `${minutes} min ago`;
  const hours = Math.floor(minutes / 60);
  if (hours < 24) return `${hours} h ago`;
  return `${Math.floor(hours / 24)} d ago`;
}

/** The chip text for a state. */
export function cloudLabel(state: CloudState, now: number): string {
  switch (state.kind) {
    case 'synced':
      return validTime(state.at) ? `Synced · ${relativeTime(state.at, now)}` : 'Synced';
    case 'syncing':
      return 'Syncing';
    case 'pending':
      return 'Waiting to sync';
    case 'conflict':
      return 'Save conflict · resolve';
    case 'notSynced':
      return 'Not synced';
    default:
      return 'Cloud saves off';
  }
}

/** The "At a glance" tile value: "Synced 4 min ago", "Waiting to sync", "Not synced", "Conflict". */
export function cloudTileValue(state: CloudState, now: number): string {
  switch (state.kind) {
    case 'synced':
      return validTime(state.at) ? `Synced ${relativeTime(state.at, now)}` : 'Synced';
    case 'conflict':
      return 'Conflict';
    case 'off':
      return 'Off';
    default:
      return cloudLabel(state, now);
  }
}

/** A game's cloud-save sync record. Live there is none until cloud sync exists (P6). */
export type CloudSync = { status: 'synced' | 'syncing'; at: string | null };

export type CloudState = { kind: 'synced' | 'syncing' | 'conflict' | 'off'; at?: string };

/** A conflict wins over any sync record; with no record the cloud is off. */
export function cloudState(input: { conflict: boolean; sync?: CloudSync | null }): CloudState {
  if (input.conflict) return { kind: 'conflict' };
  const sync = input.sync;
  if (!sync) return { kind: 'off' };
  // A missing or unparsable time degrades to plain "Synced".
  const timed = sync.status === 'synced' && !!sync.at && !Number.isNaN(Date.parse(sync.at));
  return timed ? { kind: 'synced', at: sync.at! } : { kind: sync.status };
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
      return state.at && !Number.isNaN(Date.parse(state.at))
        ? `Synced · ${relativeTime(state.at, now)}`
        : 'Synced';
    case 'syncing':
      return 'Syncing';
    case 'conflict':
      return 'Save conflict · resolve';
    default:
      return 'Cloud saves off';
  }
}

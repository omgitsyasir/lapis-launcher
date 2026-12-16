// The rail footer's one-line status: this device, and how many devices it keeps in step.

export type RailSyncState = 'off' | 'syncing' | 'synced' | 'problem';

export type RailTone = 'ok' | 'info' | 'warn' | 'muted';

export interface RailStatusInput {
  /** This device's name; blank or missing falls back to "This device". */
  deviceName: string | null | undefined;
  /** Other devices paired with this one. */
  pairedCount: number;
  sync: RailSyncState;
}

export interface RailStatus {
  text: string;
  tone: RailTone;
}

export function railStatus({ deviceName, pairedCount, sync }: RailStatusInput): RailStatus {
  const name = deviceName?.trim() || 'This device';
  const others = Math.max(0, Math.floor(pairedCount));
  switch (sync) {
    case 'off':
      return { text: `${name} · sync off`, tone: 'muted' };
    case 'problem':
      return { text: `${name} · sync problem`, tone: 'warn' };
    case 'syncing':
      return { text: `${name} · syncing…`, tone: 'info' };
    case 'synced': {
      if (others === 0) return { text: `${name} · no other devices`, tone: 'muted' };
      return { text: `${name} · ${others + 1} devices synced`, tone: 'ok' };
    }
  }
}

export interface RailSyncInput {
  remotes: readonly { status: { state: string } }[];
  /** Any pass is running (this window's, or a `syncStateChanged` of `syncing`). */
  syncing: boolean;
  /** Open save conflicts. */
  conflicts: number;
}

/** A remote in one of these states needs the player: sign in, unlock, fix, or get online. */
const NEEDS_ATTENTION = ['authRequired', 'locked', 'error', 'offline'];

/** off with no remote; syncing while a pass runs; problem for a conflict or a remote that needs a look. */
export function railSyncState({ remotes, syncing, conflicts }: RailSyncInput): RailSyncState {
  if (remotes.length === 0) return 'off';
  if (syncing) return 'syncing';
  if (conflicts > 0 || remotes.some((item) => NEEDS_ATTENTION.includes(item.status.state))) return 'problem';
  return 'synced';
}

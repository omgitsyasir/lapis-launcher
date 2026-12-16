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

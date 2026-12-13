import type { P2pState, P2pStatus } from './p2p-types';
import type { PillTone } from './status';

export const P2P_STATUS: Record<P2pState, { label: string; tone: PillTone }> = {
  unavailable: { label: 'Off', tone: 'neutral' },
  starting: { label: 'Starting', tone: 'warn' },
  running: { label: 'Running', tone: 'installed' },
  incompatible: { label: 'Incompatible', tone: 'error' },
  failed: { label: 'Failed', tone: 'error' },
};

/** The pill for the P2P extension: absent, off, or its running state. */
export function p2pStatusPill(status: P2pStatus | null): { label: string; tone: PillTone } {
  if (!status || !status.installed) return { label: 'Not installed', tone: 'neutral' };
  return P2P_STATUS[status.state];
}

const CONNECTION: Record<string, string> = {
  disconnected: 'Offline',
  dialing: 'Connecting',
  'connected-lan': 'Connected (local network)',
  'connected-wan': 'Connected (internet)',
  relayed: 'Connected (relay)',
};

export const connectionLabel = (state: string): string => CONNECTION[state] ?? state;

/** Whether a friend can be reached right now. */
export const isOnline = (state: string): boolean => state.startsWith('connected') || state === 'relayed';

export const copyText = (text: string): void => {
  void navigator.clipboard?.writeText(text).catch(() => undefined);
};

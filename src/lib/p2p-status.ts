import type { P2pState } from './p2p-types';
import type { PillTone } from './status';

export const P2P_STATUS: Record<P2pState, { label: string; tone: PillTone }> = {
  unavailable: { label: 'Off', tone: 'neutral' },
  starting: { label: 'Starting', tone: 'warn' },
  running: { label: 'Running', tone: 'installed' },
  incompatible: { label: 'Incompatible', tone: 'error' },
  failed: { label: 'Failed', tone: 'error' },
};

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

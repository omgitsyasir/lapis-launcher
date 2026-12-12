import type { GameState, TransferState } from './types';

export type PillTone = 'neutral' | 'accent' | 'installed' | 'running' | 'warn' | 'error';

export const GAME_STATUS: Record<GameState, { label: string; tone: PillTone }> = {
  installed: { label: 'Installed', tone: 'installed' },
  not_installed: { label: 'Not installed', tone: 'neutral' },
  running: { label: 'Running', tone: 'running' },
  queued: { label: 'Queued', tone: 'warn' },
  failed: { label: 'Failed', tone: 'error' },
};

export const TRANSFER_STATUS: Record<TransferState, { label: string; tone: PillTone }> = {
  active: { label: 'Downloading', tone: 'accent' },
  paused: { label: 'Paused', tone: 'warn' },
  queued: { label: 'Queued', tone: 'warn' },
  failed: { label: 'Failed', tone: 'error' },
  done: { label: 'Done', tone: 'installed' },
};

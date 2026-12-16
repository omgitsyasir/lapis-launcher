// Launch options another device wrote, waiting for this device's decision. Pure helpers.

import type { PendingAction } from './sync-types';
import type { EngineError } from './types';

/** The engine answers this when the core in use does not have the call yet. */
export const NEEDS_CORE = 'lapis.needsCore';

export const needsCore = (error: Pick<EngineError, 'code'>): boolean => error.code === NEEDS_CORE;

/** The engine's code for launching an action nobody on this device accepted yet. */
export const ACTION_PENDING = 'launch.actionPending';

export const NOTHING_RUNS = 'Nothing from another device runs here until you accept it.';

/** The device that wrote an action, for text such as "from Steam Deck". */
export const fromName = (item: Pick<PendingAction, 'fromDeviceName'>): string =>
  item.fromDeviceName?.trim() || 'another device';

/** "Launch options from Steam Deck", or from several devices when they differ. */
export function noticeText(items: readonly PendingAction[]): string {
  const names = [...new Set(items.map(fromName))];
  const from = names.length <= 2 ? names.join(' and ') : `${names.length} devices`;
  return `Launch options from ${from}`;
}

/** The executable and arguments, as one line to read before accepting. */
export function summarize(action: PendingAction['action']): string {
  const run = [action.executable, ...(action.arguments ?? [])].filter(Boolean).join(' ');
  return run || 'No command';
}

export const reasonLabel = (reason: PendingAction['reason']): string =>
  reason === 'new' ? 'New' : 'Changed';

export const idsOf = (items: readonly PendingAction[]): string[] => items.map((item) => item.actionId);

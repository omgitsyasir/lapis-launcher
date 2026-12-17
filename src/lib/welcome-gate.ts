// What the window shows while there is no identity yet.

import type { IdentityState } from './user-identity-types';

/** Launcher-owned (contract §8): where the user left the welcome wizard. */
export type WelcomeStatus = 'pending' | 'dismissed' | 'done';
/** What the window shows: the full wizard, the one-off prompt, a Finish setup button, or nothing. */
export type WelcomeGate = 'wizard' | 'prompt' | 'finish' | 'none';

export function welcomeGate(at: {
  unavailable: boolean;
  state: IdentityState | null;
  status: WelcomeStatus;
  libraryLoaded: boolean;
  games: number;
}): WelcomeGate {
  if (at.unavailable || at.state === null || at.state.state !== 'none') return 'none';
  if (at.status === 'dismissed') return 'finish';
  if (!at.libraryLoaded) return 'none';
  return at.games === 0 ? 'wizard' : 'prompt';
}

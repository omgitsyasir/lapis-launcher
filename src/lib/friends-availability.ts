// Whether the friends calls work on the pinned core, and what a fresh join waits for because of it.

import { NEEDS_CORE } from './pending-actions-logic.ts';
import type { InitialDataset } from './user-identity-types';

/** `later`: core has no friends calls yet. `error`: they exist and this one failed. */
export type FriendsAvailability = 'ready' | 'later' | 'error';

export const FRIENDS_LATER_TEXT =
  'Adding friends comes in a later Lapis update. Your profile is ready for it.';

export function friendsAvailability(error: unknown): FriendsAvailability {
  if (error === null || error === undefined) return 'ready';
  return (error as { code?: unknown }).code === NEEDS_CORE ? 'later' : 'error';
}

/** The datasets the join sync screen waits for; core reports none for friends until it has them. */
export function joinDatasets(friendsAvailable: boolean): InitialDataset[] {
  return friendsAvailable ? ['identity', 'library', 'saves', 'friends'] : ['identity', 'library', 'saves'];
}

// The mock's per-game sync state (`GameEntity.sync`), by place in the library, so every cloud
// state can be reviewed in the preview. 'empty' mode has no remotes, so no game carries one.

import type { GameSync } from '../sync-types';
import type { EngineEvent, GameEntity } from '../types';

const MINUTE = 60_000;
const ago = (minutes: number) => new Date(Date.now() - minutes * MINUTE).toISOString();

/** The library place that has an open save conflict: an installed game, so it can be resolved
 *  (the game at index 3 runs, and the engine refuses while a game runs). */
export const CONFLICT_INDEX = 4;

/** The library place whose record sync merged with another: it can be split apart again. */
export const ALIAS_INDEX = 1;
export const ALIAS_ID = 'alias-saffron-deck';

function sampleSync(index: number): GameSync {
  switch (index) {
    case 0:
    case 7:
      return { state: 'synced', lastSyncedAt: ago(4), pendingOps: 0 };
    case 1:
      return { state: 'syncing', pendingOps: 1 };
    case 3:
      return { state: 'synced', lastSyncedAt: ago(95), pendingOps: 0 };
    case CONFLICT_INDEX:
      return { state: 'conflict', pendingOps: 0 };
    default:
      return { state: 'notSynced', pendingOps: 0 };
  }
}

export function seedGameSync(games: GameEntity[], empty: boolean): void {
  if (empty) return;
  games.forEach((game, index) => {
    game.sync = sampleSync(index);
    if (index === ALIAS_INDEX) game.aliases = [ALIAS_ID];
  });
}

/** A finished pass: what was syncing or waiting is now synced. */
export function settleGameSync(games: GameEntity[], emit: (event: EngineEvent) => void): void {
  for (const game of games) {
    if (game.sync?.state !== 'syncing' && game.sync?.state !== 'pending') continue;
    game.sync = { state: 'synced', lastSyncedAt: new Date().toISOString(), pendingOps: 0 };
    emit({ type: 'gameChanged', gameId: game.id });
  }
}

/** A resolved conflict leaves the game in step. */
export function resolveGameSync(game: GameEntity | undefined): void {
  if (game) game.sync = { state: 'synced', lastSyncedAt: new Date().toISOString(), pendingOps: 0 };
}

// The mock's fetch of a save from another device and its "split a merged record": the two calls
// of SyncApi that take time or change the library. Kept apart from mock-sync.ts (line cap).

import type { SaveNode } from '../sync-types';
import type { EngineError, EngineEvent, GameEntity } from '../types';

type Emit = (event: EngineEvent) => void;

/** Steps a fetch reports, and the wait between them, so a progress bar can be seen filling. */
export const FETCH_STEPS = 4;
export const FETCH_STEP_MS = 120;

const fail = (code: string, message: string): never => {
  throw { code, message } satisfies EngineError;
};

/** Makes a node's files local, reporting progress as the engine does. */
export async function fetchWithProgress(node: SaveNode, gameId: string, emit: Emit): Promise<void> {
  if (node.blobsLocal) return;
  for (let step = 1; step <= FETCH_STEPS; step += 1) {
    await new Promise((done) => setTimeout(done, FETCH_STEP_MS));
    emit({
      type: 'saveFetchProgress', gameId, saveId: node.saveId,
      bytesDone: Math.round((node.sizeBytes * step) / FETCH_STEPS), bytesTotal: node.sizeBytes,
    });
  }
  node.blobsLocal = true;
}

/** Shows the merged-away record apart again: a new, not installed record of the same game. */
export function splitMockAlias(games: GameEntity[], aliasId: string, emit: Emit): GameEntity {
  const merged = games.find((game) => game.aliases?.includes(aliasId));
  if (!merged) return fail('sync.notAnAlias', 'That record is not merged into another.');
  merged.aliases = merged.aliases?.filter((id) => id !== aliasId);
  if (merged.aliases?.length === 0) delete merged.aliases;
  const apart: GameEntity = {
    ...structuredClone(merged),
    id: aliasId,
    canonicalId: `local:${aliasId}`,
    title: `${merged.title} (Steam Deck)`,
    state: 'Available',
    stateDetail: null,
    installDir: null,
    playtime: { devices: {} },
    capabilities: { ...merged.capabilities, canPlay: false, canUninstall: false, canConfigureOverlay: false, setup: 'notInstalled' },
  };
  delete apart.aliases;
  delete apart.sync;
  games.push(apart);
  emit({ type: 'gameChanged', gameId: merged.id });
  emit({ type: 'gameChanged', gameId: apart.id });
  return structuredClone(apart);
}

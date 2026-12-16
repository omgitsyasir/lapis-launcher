// The mock's storage usage: sizes derived from the mock library, kept in memory.

import type { GameEntity, SaveLineageEntry } from '../types';
import type { StorageApi, StorageUsage } from '../storage-types';

type Deps = { games: () => GameEntity[]; saves: () => SaveLineageEntry[] };

const HELD = new Set(['Installed', 'Running', 'Suspended']);
const SNAPSHOT_BYTES = 12_000_000;
/** The part of each snapshot's data that no save needs any more; a clean-up removes it. */
const ORPHAN_BYTES = 2_000_000;
const MEDIA_BYTES = 880_000_000;
const TRANSFER_BYTES = 24_000_000_000;

export function createMockStorage({ games, saves }: Deps): StorageApi {
  let mediaCleared = false;
  let transfersCleared = false;
  let snapshotsPruned = false;

  const measure = (): StorageUsage => {
    const installed = games().filter((game) => HELD.has(game.state));
    const empty = games().length === 0;
    return {
      measuredAt: new Date().toISOString(),
      categories: {
        games: {
          bytes: installed.reduce((sum, game) => sum + (game.installSizeBytes ?? 0), 0),
          items: installed.length,
        },
        snapshots: snapshotsPruned
          ? { bytes: saves().length * (SNAPSHOT_BYTES - ORPHAN_BYTES), items: saves().length }
          : { bytes: saves().length * SNAPSHOT_BYTES, items: saves().length },
        transfers: transfersCleared || empty ? { bytes: 0, items: 0 } : { bytes: TRANSFER_BYTES, items: 2 },
        extensions: { bytes: 1_300_000_000, items: 6 },
        media: mediaCleared || empty ? { bytes: 0, items: 0 } : { bytes: MEDIA_BYTES, items: 412 },
        library: { bytes: 14_000_000, items: 1 },
      },
    };
  };

  return {
    storageUsage: async () => measure(),
    clearStorage: async (category) => {
      if (category === 'media') mediaCleared = true;
      else if (category === 'snapshots') snapshotsPruned = true;
      else transfersCleared = true;
      return measure();
    },
  };
}

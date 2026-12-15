// The acquisition half of the mock engine: the registry and enqueueing a transfer. A mock job
// is Queued and stays so (it does not progress); events are the ones the engine emits.

import { mockRegistry } from '../mock/registry.ts';
import { acquisitionProviders } from '../registry-logic.ts';
import type { EnqueueResult, RegistryApi, TransferRequestDto } from '../registry-types';
import type {
  EngineError, EngineEvent, ExtensionsOverview, GameEntity, GameState, TransferJob,
} from '../types';

const fail = (code: string, message: string): never => {
  throw { code, message } satisfies EngineError;
};

const ACTIVE = new Set(['Queued', 'Running', 'Paused']);
const ABSOLUTE = /^(?:[a-zA-Z]:[\\/]|\\\\|\/)/;

interface Host {
  overview: ExtensionsOverview;
  games: () => GameEntity[];
  jobs: () => TransferJob[];
  emit: (event: EngineEvent) => void;
  move: (id: string, state: GameState) => void;
}

export function createMockAcquire(host: Host): RegistryApi {
  let count = 0;

  return {
    listRegistry: async () => structuredClone(mockRegistry(host.overview)),
    enqueueTransfer: async (request: TransferRequestDto): Promise<EnqueueResult> => {
      const registry = mockRegistry(host.overview);
      const provider = acquisitionProviders(registry).find((item) => item.driverKey === request.driverKey);
      if (!provider) fail('transfer.unknownProvider', 'No enabled extension provides that source.');
      if (!ABSOLUTE.test(request.destination.trim())) {
        fail('transfer.badDestination', 'Choose a full folder path to install into.');
      }
      const game = host.games().find((item) => item.canonicalId === request.canonicalId);
      const active = host.jobs().find(
        (item) => game !== undefined && item.gameId === game.id && ACTIVE.has(item.state),
      );
      if (active) return { job: structuredClone(active), alreadyActive: true };
      count += 1;
      const at = new Date().toISOString();
      const label = host.overview.extensions.find((item) => item.id === provider?.extensionId)?.displayName;
      const job: TransferJob = {
        id: `acquire-job-${count}`, kind: request.kind, state: 'Queued', gameId: game?.id ?? null,
        title: request.title, driverKey: request.driverKey, sourceLabel: label ?? null,
        destination: request.destination, steps: [], bytesDone: 0, bytesTotal: null,
        bytesPerSecond: null, logTail: [], error: null, pendingCommit: null, attempt: 1,
        createdAt: at, updatedAt: at,
      };
      host.jobs().unshift(job);
      if (game) host.move(game.id, 'Queued');
      host.emit({ type: 'transferChanged', job });
      return { job: structuredClone(job), alreadyActive: false };
    },
  };
}

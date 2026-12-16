// The sync mock's starting state: remotes, devices, one save conflict, save nodes and one
// pending launch action. 'empty' mode has no remotes, only this device and nothing pending.

import { PREVIEW_CONFLICT_INDEXES } from '../mock/cloud-sync.ts';
import { GROUP_EXTENSION } from '../sync-group.ts';
import { STORE_EXTENSION } from './mock-sync-schema.ts';
import type { GameEntity } from '../types';
import type {
  DeviceDto, PendingAction, RemoteDto, SaveNode, SyncConflict,
} from '../sync-types';

export const THIS_DEVICE = 'dev-desktop';

const MINUTE = 60_000;
const ago = (minutes: number) => new Date(Date.now() - minutes * MINUTE).toISOString();

export interface MockSyncState {
  remotes: RemoteDto[];
  devices: DeviceDto[];
  conflicts: SyncConflict[];
  nodes: Map<string, SaveNode[]>;
  pending: Map<string, PendingAction[]>;
}

const thisDevice = (): DeviceDto => ({
  deviceId: THIS_DEVICE, name: 'Desktop', os: 'windows', isThisDevice: true,
  lastSeenAt: ago(0), lastSyncAt: ago(4), via: [],
});

const ALL_DATASETS: RemoteDto['datasets'] = [
  'library', 'playtime', 'achievements', 'history', 'configProfiles', 'saves',
];

/** Drive works (encrypted); S3 lacks its keys (edit settings); OneDrive needs a browser sign-in. */
function remotes(): RemoteDto[] {
  return [
    {
      remoteId: 'remote-gdrive', extensionId: STORE_EXTENSION, name: 'Google Drive',
      datasets: [...ALL_DATASETS], config: { backend: 'gdrive' }, secretsSet: [], secretStoreAvailable: true,
      status: { state: 'ok', usedBytes: 1_200_000_000, quotaBytes: 15_000_000_000 },
      lastSyncAt: ago(4),
    },
    {
      remoteId: 'remote-s3', extensionId: STORE_EXTENSION, name: 'S3 bucket', datasets: ['saves'],
      config: { backend: 's3', bucket: 'lapis-saves', region: 'eu-west-1', encryption: 'none' },
      secretsSet: [], secretStoreAvailable: true,
      status: {
        state: 'authRequired', action: 'editConfig', code: 'remote.missing-keys',
        message: 'This storage needs its keys.',
      },
      lastSyncAt: null,
    },
    {
      remoteId: 'remote-onedrive', extensionId: STORE_EXTENSION, name: 'OneDrive',
      datasets: [...ALL_DATASETS], config: { backend: 'onedrive', encryption: 'none' }, secretsSet: [],
      secretStoreAvailable: true,
      status: {
        state: 'authRequired', action: 'authorize', code: 'remote.auth-required',
        message: 'Sign in to continue.',
      },
      lastSyncAt: null,
    },
    {
      // The device group ("My devices"): shown in the My devices header, not under clouds and folders.
      remoteId: 'remote-devices', extensionId: GROUP_EXTENSION, name: 'My devices',
      datasets: [...ALL_DATASETS], config: {}, secretsSet: [], secretStoreAvailable: true,
      status: { state: 'degraded', code: 'remote.member-offline', message: 'Some devices are offline.' },
      lastSyncAt: ago(2),
    },
  ];
}

function devices(): DeviceDto[] {
  return [
    thisDevice(),
    {
      deviceId: 'dev-deck', name: 'Steam Deck', os: 'linux', isThisDevice: false,
      lastSeenAt: ago(120), lastSyncAt: ago(120), via: ['remote-gdrive'],
    },
  ];
}

function conflict(game: GameEntity): SyncConflict {
  return {
    id: 'sc_preview1', dataset: 'saves', gameId: game.id, detectedAt: ago(45),
    sides: [
      {
        side: 'local', saveId: 'sv-local-1', deviceId: THIS_DEVICE, deviceName: 'Desktop',
        savedAt: ago(300), sizeBytes: 14_200_000, playtimeSeconds: 41_400,
      },
      {
        side: 'remote', saveId: 'sv-remote-1', deviceId: 'dev-deck', deviceName: 'Steam Deck',
        savedAt: ago(130), sizeBytes: 13_900_000, playtimeSeconds: 39_000,
      },
    ],
  };
}

function nodes(): SaveNode[] {
  const node = (over: Partial<SaveNode> & Pick<SaveNode, 'saveId' | 'deviceId' | 'savedAt'>): SaveNode => ({
    parents: [], deviceName: null, label: null, reason: null, sizeBytes: 14_000_000,
    playtimeSeconds: null, conflict: false, isHead: false, headOf: [], blobsLocal: true, ...over,
  });
  return [
    node({
      saveId: 'sv-3', parents: ['sv-2'], deviceId: 'dev-deck', deviceName: 'Steam Deck',
      savedAt: ago(130), isHead: true, headOf: ['dev-deck'], blobsLocal: false, reason: 'exit',
    }),
    node({
      saveId: 'sv-2', parents: ['sv-1'], deviceId: THIS_DEVICE, deviceName: 'Desktop',
      savedAt: ago(1500), reason: 'exit',
    }),
    node({
      saveId: 'sv-1', deviceId: 'dev-deck', deviceName: 'Steam Deck', savedAt: ago(4000), reason: 'exit',
    }),
  ];
}

function tool(): PendingAction {
  return {
    actionId: 'tool',
    action: { name: 'Trainer', isPrimary: false, executable: 'tools/trainer.exe', kind: 'tool' },
    fromDeviceId: 'dev-deck', fromDeviceName: 'Steam Deck', reason: 'new',
  };
}

export function seedSync(games: GameEntity[], empty: boolean): MockSyncState {
  const state: MockSyncState = {
    remotes: [], devices: [thisDevice()], conflicts: [], nodes: new Map(), pending: new Map(),
  };
  if (empty) return state;
  state.remotes = remotes();
  state.devices = devices();
  const first = games[0];
  if (first) {
    state.nodes.set(first.id, nodes());
    state.pending.set(first.id, [tool()]);
  }
  const conflicted = PREVIEW_CONFLICT_INDEXES.map((index) => games[index]).filter((game) => game);
  state.conflicts = conflicted.map(conflict);
  return state;
}

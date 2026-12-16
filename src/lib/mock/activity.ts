import type { SaveLineageEntry, TransferJob, TransferState } from '../types';

type JobRow = [
  id: string, gameId: string, title: string, state: TransferState,
  done: number, total: number | null, speed: number | null,
];

const jobs: JobRow[] = [
  ['t1', 'frostline-survey', 'Frostline Survey', 'Running', 3.9e9, 9.6e9, 42_600_000],
  ['t2', 'orchid-protocol', 'Orchid Protocol', 'Paused', 11.2e9, 44e9, null],
  ['t3', 'rosewire-arena', 'Rosewire Arena patch', 'Failed', 0.4e9, 2.1e9, null],
];

export function mockTransfers(): TransferJob[] {
  return jobs.map(([id, gameId, title, state, bytesDone, bytesTotal, bytesPerSecond]) => ({
    id, gameId, title, state, bytesDone, bytesTotal, bytesPerSecond,
    kind: 'Depot',
    driverKey: 'depot',
    sourceLabel: 'Depot downloader',
    destination: `D:\\Games\\${title}`,
    steps: [],
    logTail: [],
    error:
      state === 'Failed'
        ? { code: 'tree.mismatch', message: 'Hash mismatch in the downloaded files.', retryable: true, action: 'Resume to fetch them again.' }
        : null,
    pendingCommit: null,
    attempt: 1,
    createdAt: '2026-12-12T08:00:00Z',
    updatedAt: '2026-12-12T09:00:00Z',
  }));
}

type Category = SaveLineageEntry['categories'];
type SaveRow = [gameId: string, saveId: string, savedAt: string, note: string | null, categories: Category];

// `[]` is an older or remote entry: the panels fall back to the game's current rules.
const saves: SaveRow[] = [
  ['verdant-hollow', '9f3a1c7e', '2026-12-12T09:00:00Z', 'Before the thaw', ['save', 'config']],
  ['ember-vault', 'c04b82d1', '2026-12-09T20:14:00Z', 'Changed outside Lapis', ['save']],
  ['tidewake', '51e9aa04', '2026-12-01T22:03:00Z', null, []],
  ['neon-courier', '7b2d6f90', '2026-11-14T14:18:00Z', null, ['save', 'emulator']],
];

export function mockSaves(): SaveLineageEntry[] {
  return saves.map(([gameId, saveId, savedAt, note, categories]) => ({
    gameId, saveId, savedAt, note, categories,
    provider: 'local',
    parentSaveId: null,
    deviceId: 'preview',
    recordedAt: savedAt,
    label: null,
    sizeBytes: null,
    conflict: false,
  }));
}

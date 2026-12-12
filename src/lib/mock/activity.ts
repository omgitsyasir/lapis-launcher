import type { LogLine, SaveSnapshot, Transfer } from '../types';

export function mockTransfers(): Transfer[] {
  return [
    { id: 't1', gameId: 'frostline-survey', title: 'Frostline Survey', state: 'active', bytesDone: 3.9e9, bytesTotal: 9.6e9, speedBps: 42_600_000 },
    { id: 't2', gameId: 'orchid-protocol', title: 'Orchid Protocol', state: 'paused', bytesDone: 11.2e9, bytesTotal: 44e9, speedBps: 0 },
    { id: 't3', gameId: 'rosewire-arena', title: 'Rosewire Arena patch', state: 'failed', bytesDone: 0.4e9, bytesTotal: 2.1e9, speedBps: 0 },
  ];
}

export function mockSaves(): SaveSnapshot[] {
  return [
    { id: 's1', gameId: 'verdant-hollow', title: 'Verdant Hollow', label: 'Autosave before the thaw', createdAt: '2026-12-12T09:00:00Z', sizeBytes: 4_200_000, hash: '9f3a1c7e', conflict: false },
    { id: 's2', gameId: 'ember-vault', title: 'Ember Vault', label: 'Cloud and local differ', createdAt: '2026-12-09T20:14:00Z', sizeBytes: 11_800_000, hash: 'c04b82d1', conflict: true },
    { id: 's3', gameId: 'tidewake', title: 'Tidewake', label: 'Lighthouse reached', createdAt: '2026-12-01T22:03:00Z', sizeBytes: 2_600_000, hash: '51e9aa04', conflict: false },
    { id: 's4', gameId: 'gravel-and-ash', title: 'Gravel & Ash', label: 'Chapter 4 start', createdAt: '2026-11-14T14:18:00Z', sizeBytes: 900_000, hash: '7b2d6f90', conflict: false },
  ];
}

export function mockLogs(): LogLine[] {
  return [
    { id: 1, at: '09:01:52', level: 'info', source: 'saves', message: 'Snapshot 9f3a1c7e stored for Verdant Hollow' },
    { id: 2, at: '09:02:03', level: 'info', source: 'launch', message: 'Started Verdant Hollow' },
    { id: 3, at: '09:05:40', level: 'info', source: 'transfers', message: 'Frostline Survey: verifying chunk 118 of 290' },
    { id: 4, at: '09:11:17', level: 'warn', source: 'transfers', message: 'Orchid Protocol paused by user' },
    { id: 5, at: '09:14:09', level: 'error', source: 'transfers', message: 'Rosewire Arena patch failed: hash mismatch' },
    { id: 6, at: '09:20:31', level: 'warn', source: 'saves', message: 'Ember Vault has a save conflict' },
  ];
}

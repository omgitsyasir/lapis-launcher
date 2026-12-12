import { invoke } from '@tauri-apps/api/core';
import { mockLogs, mockSaves, mockTransfers } from './mock/activity';
import { mockGames } from './mock/games';
import { mockPlaytime } from './mock/stats';
import type { EngineStatus, Game, LapisApi, LogLine, PlaytimeStats, SaveSnapshot, Transfer } from './types';

export const isTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

export interface Connection {
  api: LapisApi;
  /** True while the data on screen is mock data rather than engine data. */
  isPreviewData: boolean;
}

const mockApi: LapisApi = {
  listGames: async () => mockGames(),
  listTransfers: async () => mockTransfers(),
  listSaves: async () => mockSaves(),
  listLogs: async () => mockLogs(),
  getPlaytimeStats: async () => mockPlaytime(),
};

const tauriApi: LapisApi = {
  listGames: () => invoke<Game[]>('list_games'),
  listTransfers: () => invoke<Transfer[]>('list_transfers'),
  listSaves: () => invoke<SaveSnapshot[]>('list_saves'),
  listLogs: () => invoke<LogLine[]>('list_logs'),
  getPlaytimeStats: () => invoke<PlaytimeStats>('get_playtime_stats'),
};

export async function connect(): Promise<Connection> {
  if (isTauri) {
    try {
      const status = await invoke<EngineStatus>('get_engine_status');
      if (status.connected) return { api: tauriApi, isPreviewData: false };
    } catch (error) {
      console.warn('Engine status unavailable, using preview data', error);
    }
  }
  return { api: mockApi, isPreviewData: true };
}

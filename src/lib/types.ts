export type GameState = 'installed' | 'not_installed' | 'running' | 'queued' | 'failed';

export interface Game {
  id: string;
  title: string;
  developer: string;
  genre: string;
  description: string;
  version: string;
  cover: string;
  state: GameState;
  playtimeMinutes: number;
  lastPlayed: string | null;
  sizeBytes: number;
}

export type TransferState = 'active' | 'paused' | 'queued' | 'failed' | 'done';

export interface Transfer {
  id: string;
  gameId: string;
  title: string;
  state: TransferState;
  bytesDone: number;
  bytesTotal: number;
  speedBps: number;
}

export interface SaveSnapshot {
  id: string;
  gameId: string;
  title: string;
  label: string;
  createdAt: string;
  sizeBytes: number;
  hash: string;
  conflict: boolean;
}

export type LogLevel = 'info' | 'warn' | 'error';

export interface LogLine {
  id: number;
  at: string;
  level: LogLevel;
  source: string;
  message: string;
}

export interface PlaytimeDay {
  date: string;
  minutes: number;
}

export interface PlaytimeStats {
  days: PlaytimeDay[];
  totalMinutes: number;
}

export interface EngineStatus {
  connected: boolean;
}

export interface LapisApi {
  listGames(): Promise<Game[]>;
  listTransfers(): Promise<Transfer[]>;
  listSaves(): Promise<SaveSnapshot[]>;
  listLogs(): Promise<LogLine[]>;
  getPlaytimeStats(): Promise<PlaytimeStats>;
}

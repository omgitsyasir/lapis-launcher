// Editing, adding and refreshing games (lapis-engine v0.1.0-beta.2 wire types).

import type { GameEntity } from './types';

export type Os = 'windows' | 'linux' | 'macos';
export type Arch = 'x86' | 'x64' | 'arm64';
export type ActionKind = 'game' | 'tool' | 'config' | 'server' | 'editor' | 'other';

export interface LaunchAction {
  name: string;
  isPrimary: boolean;
  executable?: string;
  arguments?: string[];
  workingDir?: string | null;
  os?: Os[];
  runtime?: unknown;
  env?: Record<string, string>;
  id?: string;
  requiresDlc?: string | null;
  branch?: string | null;
  arch?: Arch | null;
  kind?: ActionKind;
  /** Another device wrote it and this device has not accepted it; it cannot be launched yet. */
  pending?: boolean;
}

export interface SavePathRule {
  path: string;
  kind: 'File' | 'Registry';
  os: Os[];
  workingDir: string | null;
  isRegex: boolean;
  include: string[];
  recursive: boolean;
  store: string | null;
}

export interface AddGameInput {
  title: string;
  installDir: string;
  /** Like `steam:1740300`; empty makes a `local:` id. */
  canonicalId?: string;
}

export interface RefreshResult {
  game: GameEntity;
  provider: string;
  skipped: string[];
}

export interface LibraryEditApi {
  /** The folder the person picked, or `null` if they cancelled. */
  pickFolder(): Promise<string | null>;
  addLocalGame(input: AddGameInput): Promise<GameEntity>;
  setGameActions(gameId: string, actions: LaunchAction[]): Promise<GameEntity>;
  setGameSavePaths(gameId: string, rules: SavePathRule[]): Promise<GameEntity>;
  refreshMetadata(gameId: string, replace: boolean): Promise<RefreshResult>;
  cancelMetadataRefresh(gameId: string): Promise<boolean>;
}

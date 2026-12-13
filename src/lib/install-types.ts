// Setup status, install folder and emulator saves (lapis-core beta.4).

import type { GameEntity } from './types';

/** Whether a game can be launched here; the engine derives it, the mock mirrors it. */
export type SetupStatus = 'notInstalled' | 'needsSetup' | 'ready';

export type EmulatorSaves = 'perGame' | 'shared';

export interface EmulatorSaveDir {
  path: string;
  /** The first launch with an emulator makes the folder. */
  exists: boolean;
  mode: EmulatorSaves;
}

export interface GameSetupApi {
  /** Engine errors: game.invalidId, game.idInUse, game.running, metadata.busy, transfer.active. */
  relinkGame(gameId: string, canonicalId: string): Promise<GameEntity>;
  /** `null` forgets the folder. Errors: game.invalidInstallDir, game.installDirTaken. */
  setInstallDir(gameId: string, path: string | null): Promise<GameEntity>;
  /** Error: game.notInstalled. */
  recalculateInstallSize(gameId: string): Promise<number>;
  emulatorSaveDir(gameId: string): Promise<EmulatorSaveDir>;
  openEmulatorSaveDir(gameId: string): Promise<void>;
  emulatorSavesMode(): Promise<EmulatorSaves>;
  setEmulatorSavesMode(mode: EmulatorSaves): Promise<void>;
  /** A file the person picked, or `null` if they cancelled. */
  pickExecutable(installDir: string | null): Promise<string | null>;
}

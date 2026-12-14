// The install-folder half of the mock engine: relink, install folder, emulator saves.

import type { EmulatorSaveDir, EmulatorSaves, GameSetupApi } from '../install-types';
import { parseStoreId } from '../setup-logic';
import type { EngineError, EngineEvent, GameEntity } from '../types';
import { withEffective } from './mock-details';

const fail = (code: string, message: string): never => {
  throw { code, message } satisfies EngineError;
};

const SIZE = 1_234_567_890;

interface Host {
  games: () => GameEntity[];
  game: (id: string) => GameEntity;
  emit: (event: EngineEvent) => void;
}

const isAbsolute = (path: string) => /^([A-Za-z]:[\\/]|\/|\\\\)/.test(path);
const live = (game: GameEntity) => game.state === 'Running' || game.state === 'Suspended';

export function createMockSetup({ games, game, emit }: Host): GameSetupApi {
  let savesMode: EmulatorSaves = 'perGame';
  const changed = (target: GameEntity): GameEntity => {
    emit({ type: 'gameChanged', gameId: target.id });
    return withEffective(target);
  };
  const notRunning = (target: GameEntity) => {
    if (live(target)) fail('game.running', 'Close the game first.');
  };

  return {
    relinkGame: async (gameId, canonicalId) => {
      const target = game(gameId);
      const parsed = parseStoreId(canonicalId);
      if (!parsed.ok) fail('game.invalidId', parsed.message);
      const id = parsed.ok ? parsed.id : '';
      notRunning(target);
      if (games().some((item) => item.id !== gameId && item.canonicalId === id)) {
        fail('game.idInUse', 'Another game in the library has that id.');
      }
      if (target.canonicalId === id) return withEffective(target);
      target.canonicalId = id;
      return changed(target);
    },
    setInstallDir: async (gameId, path) => {
      const target = game(gameId);
      notRunning(target);
      if (path === null) {
        target.installDir = null;
        target.state = 'Catalog';
        target.capabilities.canPlay = false;
        return changed(target);
      }
      const dir = path.trim();
      if (!isAbsolute(dir) || dir.split(/[/\\]/).includes('..') || dir.includes('.lapis-staging')) {
        fail('game.invalidInstallDir', 'That folder cannot be used as an install folder.');
      }
      if (games().some((item) => item.id !== gameId && item.installDir === dir)) {
        fail('game.installDirTaken', 'Another game uses that folder.');
      }
      target.installDir = dir;
      const playable = (target.actions ?? [null]).length > 0;
      target.state = playable ? 'Installed' : 'Staged';
      target.stateDetail = null;
      target.capabilities.canPlay = playable;
      return changed(target);
    },
    recalculateInstallSize: async (gameId) => {
      const target = game(gameId);
      if (target.installDir === null) fail('game.notInstalled', 'The game has no install folder.');
      target.installSizeBytes ??= SIZE;
      changed(target);
      return target.installSizeBytes ?? SIZE;
    },
    emulatorSaveDir: async (gameId): Promise<EmulatorSaveDir> => {
      const target = game(gameId);
      return {
        path: `C:\\LapisData\\emulator-saves\\${gameId}`,
        exists: target.overlay.layers.length > 0,
        mode: savesMode,
      };
    },
    emulatorSavesMode: async () => savesMode,
    setEmulatorSavesMode: async (mode) => {
      if (mode !== 'perGame' && mode !== 'shared') fail('settings.invalid', 'Unknown saves mode.');
      savesMode = mode;
    },
    openEmulatorSaveDir: async (gameId) => {
      game(gameId);
    },
    pickExecutable: async (installDir) =>
      installDir ? `${installDir}\\Game.exe` : 'C:\\Tools\\processor.exe',
  };
}

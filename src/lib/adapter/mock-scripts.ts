// The scripts half of the mock engine: validation as the engine does it, kept in memory.

import type {
  GameScripts, Hook, ScriptHook, ScriptReport, ScriptsApi, ScriptsSettings,
} from '../script-types';
import type { EngineError, EngineEvent, GameEntity } from '../types';
import { withEffective } from './mock-details';

const fail = (code: string, message: string): never => {
  throw { code, message } satisfies EngineError;
};

interface Host {
  game: (id: string) => GameEntity;
  emit: (event: EngineEvent) => void;
}

const none = (): GameScripts => ({ preLaunch: null, postLaunch: null, postExit: null });

function check(hook: ScriptHook | null): void {
  if (!hook) return;
  const { timeoutSeconds: seconds, script, path } = hook;
  if (seconds !== null && !(Number.isInteger(seconds) && seconds >= 1 && seconds <= 600)) {
    fail('script.invalid', `The timeout must be 1 to 600 seconds, not ${seconds}.`);
  }
  if (script !== null && !script.trim()) fail('script.invalid', 'The script text is empty.');
  if (script?.trim() && path.trim()) fail('script.invalid', 'A script has a path or inline text, not both.');
}

const checkAll = (scripts: GameScripts) =>
  [scripts.preLaunch, scripts.postLaunch, scripts.postExit].forEach(check);

export function createMockScripts({ game, emit }: Host): ScriptsApi {
  let settings: ScriptsSettings = { enabled: false, global: none() };

  return {
    scriptsSettings: async () => structuredClone(settings),
    setScriptsSettings: async (next) => {
      checkAll(next.global);
      settings = structuredClone(next);
    },
    setGameScripts: async (gameId, scripts) => {
      const target = game(gameId);
      checkAll(scripts);
      target.scripts = structuredClone(scripts);
      emit({ type: 'gameChanged', gameId });
      return withEffective(target);
    },
    testScript: async (gameId, hook: Hook, script): Promise<ScriptReport> => {
      if (!script.path.trim() && !script.script?.trim()) fail('script.invalid', 'The script is empty.');
      check(script);
      if (gameId !== null && game(gameId).installDir === null) {
        fail('game.notInstalled', 'The game is not installed here.');
      }
      return { hook, exitCode: 0, timedOut: false, durationMs: 42, stdoutTail: 'preview', stderrTail: '' };
    },
  };
}

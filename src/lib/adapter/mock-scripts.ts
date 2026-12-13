// The scripts half of the mock engine: validation as the engine does it, kept in memory.

import { hookProblem } from '../script-check';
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
  const problem = hookProblem(hook);
  if (problem) fail('script.invalid', problem);
  // The mock is a Windows host.
  if (hook.script !== null && hook.shell === 'sh') {
    fail('script.invalid', 'Sh scripts are not supported on Windows.');
  }
}

/** A deterministic run, decided by the text alone: `sleep` times out, `exit N` exits with N. */
function run(hook: Hook, script: ScriptHook): ScriptReport {
  const base = { hook, timedOut: false, durationMs: 42, stderrTail: '' };
  if (script.script === null) {
    const name = script.path.split(/[/\\]/).pop() ?? script.path;
    return { ...base, exitCode: 0, stdoutTail: `ran ${name}` };
  }
  const text = script.script;
  if (text.includes('sleep')) {
    const seconds = script.timeoutSeconds ?? 30;
    return { ...base, exitCode: null, timedOut: true, durationMs: seconds * 1000, stdoutTail: '', stderrTail: 'timed out' };
  }
  const code = /exit\s+(\d+)/.exec(text)?.[1];
  if (code !== undefined) {
    const exitCode = Number(code);
    return { ...base, exitCode, stdoutTail: '', stderrTail: exitCode === 0 ? '' : `exited with ${exitCode}` };
  }
  const last = text.trim().split(/\r?\n/).pop()?.trim().slice(0, 200) ?? '';
  return { ...base, exitCode: 0, stdoutTail: last };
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
      return run(hook, script);
    },
  };
}

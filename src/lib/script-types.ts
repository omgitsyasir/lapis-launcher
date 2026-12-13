// Launch scripts (lapis-domain script.rs, lapis-launch ScriptReport), serde camelCase.

import type { GameEntity } from './types';

export type ScriptShell = 'powershell' | 'cmd' | 'sh';
export type Hook = 'preLaunch' | 'postLaunch' | 'postExit';

export interface ScriptHook {
  path: string;
  arguments: string[];
  /** 1 to 600; `null` is the engine's default. */
  timeoutSeconds: number | null;
  continueOnError: boolean;
  /** Inline text, used instead of `path`. */
  script: string | null;
  /** `null` is the host's default shell. */
  shell: ScriptShell | null;
  /** Whether the global hook of the same kind runs first. */
  runGlobal: boolean;
}

export interface GameScripts {
  preLaunch: ScriptHook | null;
  postLaunch: ScriptHook | null;
  postExit: ScriptHook | null;
}

export interface ScriptsSettings {
  enabled: boolean;
  global: GameScripts;
}

export interface ScriptReport {
  hook: Hook;
  exitCode: number | null;
  timedOut: boolean;
  durationMs: number;
  stdoutTail: string;
  stderrTail: string;
}

/** Errors: script.invalid, game.notInstalled, game.notFound. */
export interface ScriptsApi {
  scriptsSettings(): Promise<ScriptsSettings>;
  setScriptsSettings(settings: ScriptsSettings): Promise<void>;
  setGameScripts(gameId: string, scripts: GameScripts): Promise<GameEntity>;
  testScript(gameId: string | null, hook: Hook, script: ScriptHook): Promise<ScriptReport>;
}

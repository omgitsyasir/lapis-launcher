// The editable form of launch hooks: what the Scripts tab and Settings bind to.
// Pure, so node --test can load it.

import { hookProblem } from './script-check.ts';
import type {
  GameScripts, Hook, ScriptHook, ScriptReport, ScriptShell,
} from './script-types';

export type HookMode = 'none' | 'inline' | 'file';

export interface HookDraft {
  mode: HookMode;
  shell: ScriptShell;
  text: string;
  path: string;
  /** Kept as they came; there is no UI for them. */
  args: string[];
  /** Blank means the engine's default. */
  timeout: string;
  continueOnError: boolean;
  runGlobal: boolean;
}

export type ScriptsDraft = Record<Hook, HookDraft>;

export const HOOKS: Hook[] = ['preLaunch', 'postLaunch', 'postExit'];

export const HOOK_LABELS: Record<Hook, string> = {
  preLaunch: 'Before launch',
  postLaunch: 'After launch',
  postExit: 'After exit',
};

export const SHELL_LABELS: Record<ScriptShell, string> = {
  powershell: 'PowerShell',
  cmd: 'cmd (Windows)',
  sh: 'sh (Linux/macOS)',
};

const TIMEOUT_TEXT = 'The timeout must be a whole number from 1 to 600 seconds.';

export function parseTimeout(text: string): number | null | 'invalid' {
  const trimmed = text.trim();
  if (!trimmed) return null;
  if (!/^\d+$/.test(trimmed)) return 'invalid';
  const seconds = Number(trimmed);
  return seconds >= 1 && seconds <= 600 ? seconds : 'invalid';
}

/** An invalid timeout is sent as an out-of-range integer so the engine refuses the save. */
function invalidSeconds(text: string): number {
  const trimmed = text.trim();
  return /^-?\d+$/.test(trimmed) ? Number(trimmed) : 0;
}

export function hookDraftFrom(hook: ScriptHook | null): HookDraft {
  if (!hook) {
    return {
      mode: 'none', shell: 'powershell', text: '', path: '', args: [], timeout: '',
      continueOnError: false, runGlobal: true,
    };
  }
  const mode: HookMode = hook.script?.trim() ? 'inline' : hook.path.trim() ? 'file' : 'none';
  return {
    mode,
    shell: hook.shell ?? 'powershell',
    text: hook.script ?? '',
    path: hook.path,
    args: [...hook.arguments],
    timeout: hook.timeoutSeconds === null ? '' : String(hook.timeoutSeconds),
    continueOnError: hook.continueOnError,
    runGlobal: hook.runGlobal,
  };
}

export function hookFromDraft(draft: HookDraft): ScriptHook | null {
  if (draft.mode === 'none') {
    if (draft.runGlobal) return null;
    return {
      path: '', arguments: [], timeoutSeconds: null, continueOnError: false,
      script: null, shell: null, runGlobal: false,
    };
  }
  const parsed = parseTimeout(draft.timeout);
  const common = {
    // A bad timeout is sent as written (0 when not a number) so the engine refuses the save.
    timeoutSeconds: parsed === 'invalid' ? invalidSeconds(draft.timeout) : parsed,
    continueOnError: draft.continueOnError,
    runGlobal: draft.runGlobal,
  };
  if (draft.mode === 'inline') {
    return { path: '', arguments: [], script: draft.text, shell: draft.shell, ...common };
  }
  return { path: draft.path.trim(), arguments: [...draft.args], script: null, shell: null, ...common };
}

export const scriptsDraftFrom = (scripts: GameScripts | undefined): ScriptsDraft => ({
  preLaunch: hookDraftFrom(scripts?.preLaunch ?? null),
  postLaunch: hookDraftFrom(scripts?.postLaunch ?? null),
  postExit: hookDraftFrom(scripts?.postExit ?? null),
});

export const scriptsFromDraft = (draft: ScriptsDraft): GameScripts => ({
  preLaunch: hookFromDraft(draft.preLaunch),
  postLaunch: hookFromDraft(draft.postLaunch),
  postExit: hookFromDraft(draft.postExit),
});

/** What is wrong with the hook as written, or null. */
export function hookDraftProblem(draft: HookDraft): string | null {
  if (draft.mode === 'none') return null;
  if (draft.mode === 'inline' && !draft.text.trim()) return 'Write the script, or turn the hook off.';
  if (draft.mode === 'file' && !draft.path.trim()) return 'Choose a file, or turn the hook off.';
  const hook = hookFromDraft(draft);
  const problem = hook ? hookProblem({ ...hook, timeoutSeconds: null }) : null;
  if (problem) return problem;
  return parseTimeout(draft.timeout) === 'invalid' ? TIMEOUT_TEXT : null;
}

export function reportSummary(report: ScriptReport): string {
  if (report.timedOut) return `Timed out after ${(report.durationMs / 1000).toFixed(1)} s`;
  if (report.exitCode === null) return `Ended without an exit code in ${report.durationMs} ms`;
  return `Exit code ${report.exitCode} in ${report.durationMs} ms`;
}

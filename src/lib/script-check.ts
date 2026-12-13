// The engine's OS-independent rules for a launch hook (lapis-domain script.rs).
// Shell-vs-OS is not checked here: the UI does not know the host OS. Pure, so node --test loads it.

import type { ScriptHook } from './script-types';

export const MAX_SCRIPT_BYTES = 65536;
export const MIN_TIMEOUT_SECONDS = 1;
export const MAX_TIMEOUT_SECONDS = 600;

export const isAbsolutePath = (path: string): boolean => /^([A-Za-z]:[\\/]|\/|\\\\)/.test(path);

/** Why the engine would refuse this hook, or null when it would accept it. */
export function hookProblem(hook: ScriptHook): string | null {
  const text = hook.script;
  const path = hook.path.trim();
  if (text !== null && path) return 'A script has a path or inline text, not both.';
  if (text !== null) {
    if (new TextEncoder().encode(text).length > MAX_SCRIPT_BYTES) {
      return `The script is larger than ${MAX_SCRIPT_BYTES / 1024} KiB.`;
    }
    if (text.includes('\0')) return 'The script contains a NUL character.';
    if (!text.trim()) return 'The script text is empty.';
  } else if (path && !isAbsolutePath(path)) {
    return 'The script path must be absolute.';
  }
  const seconds = hook.timeoutSeconds;
  if (seconds !== null
    && !(Number.isInteger(seconds) && seconds >= MIN_TIMEOUT_SECONDS && seconds <= MAX_TIMEOUT_SECONDS)) {
    return `The timeout must be ${MIN_TIMEOUT_SECONDS} to ${MAX_TIMEOUT_SECONDS} seconds, not ${seconds}.`;
  }
  return null;
}

// How the status of `lapis-discord` reads in Settings > Discord. Pure.

import { discordProblemText } from './discord-errors.ts';
import type { DiscordStatus } from './discord-types';

export type ChipTone = 'installed' | 'neutral' | 'warn';

export interface StatusChip {
  tone: ChipTone;
  label: string;
}

/** What a problem's fix button does; `null` for a code with no fix. */
export type ProblemFix = 'open-game' | 'update-extension';

const isObject = (value: unknown): value is Record<string, unknown> =>
  typeof value === 'object' && value !== null && !Array.isArray(value);

/** Reads a `statusChanged` notification; `null` when it is not the documented shape. */
export function parseDiscordStatus(params: unknown): DiscordStatus | null {
  if (!isObject(params)) return null;
  if (params.discord !== 'connected' && params.discord !== 'disconnected') return null;
  if (typeof params.showing !== 'boolean') return null;
  const raw = params.problem;
  const problem = isObject(raw) && typeof raw.code === 'string'
    ? { code: raw.code, message: typeof raw.message === 'string' ? raw.message : '' }
    : undefined;
  return { discord: params.discord, showing: params.showing, ...(problem ? { problem } : {}), extension: 'running' };
}

export function statusChip(status: DiscordStatus): StatusChip {
  if (status.extension === 'notInstalled') return { tone: 'neutral', label: 'Extension not installed' };
  if (status.extension === 'notRunning') return { tone: 'warn', label: 'Extension not running' };
  if (status.discord === 'disconnected') return { tone: 'warn', label: 'Discord not running' };
  return status.showing
    ? { tone: 'installed', label: 'Connected \u00b7 showing' }
    : { tone: 'neutral', label: 'Connected \u00b7 hidden' };
}

export const FIX_LABELS: Record<ProblemFix, string> = {
  'open-game': 'Choose a game',
  'update-extension': 'Update the Discord extension',
};

/** What a status problem shows: the sentence and the one fix it has, by exact code.
 *  `discord.library-missing` means an older `lapis-discord` is installed: permissions come from
 *  the manifest and are approved at install, so the fix is updating (or reinstalling) the
 *  extension, which approves `library` and starts a fresh sidecar. Other codes show the
 *  extension's own message and no fix. */
export function problemView(problem: { code: string; message: string }): {
  message: string;
  fix: ProblemFix | null;
} {
  switch (problem.code) {
    case 'discord.library-missing':
      return { message: discordProblemText(problem), fix: 'update-extension' };
    case 'discord.application-id-missing':
      return { message: discordProblemText(problem), fix: 'open-game' };
    default:
      // `discord.invalid-setting` is a build issue, and a code not known yet is not ours to fix.
      return { message: discordProblemText(problem), fix: null };
  }
}

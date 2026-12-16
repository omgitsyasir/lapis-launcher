// Plain wording for the problems `lapis-discord` reports, in one place.

import type { EngineError } from './types';

const TEXT: Record<string, string> = {
  'discord.application-id-missing': 'Discord app id not configured.',
};

/** The sentence for a problem the extension reports; its own message when the code is new. */
export const discordProblemText = (problem: Pick<EngineError, 'code' | 'message'>): string =>
  TEXT[problem.code] ?? problem.message;

// Plain wording for the problems `lapis-discord` reports, in one place.

import type { EngineError } from './types';

const TEXT: Record<string, string> = {
  'discord.application-id-missing': 'Discord app id not configured.',
  'discord.library-missing': 'This Discord extension is too old to read your library. Update it.',
};

/** The sentence for a problem the extension reports; its own message when the code is new. */
export const discordProblemText = (problem: Pick<EngineError, 'code' | 'message'>): string =>
  TEXT[problem.code] ?? problem.message;

const unescape = (token: string) => token.replace(/~1/g, '/').replace(/~0/g, '~');

/** The Discord settings an `extension.invalidGameSettings` error names: the first segment of
 *  each JSON pointer in `data.paths` (`/buttons/1/url` is `buttons`), each once. */
export function invalidSettingFields(error: Pick<EngineError, 'code' | 'data'>): string[] {
  if (error.code !== 'extension.invalidGameSettings') return [];
  const paths = (error.data as { paths?: unknown } | undefined)?.paths;
  if (!Array.isArray(paths)) return [];
  const keys = paths
    .filter((path): path is string => typeof path === 'string')
    .map((path) => unescape(path.replace(/^\//, '').split('/')[0] ?? ''))
    .filter((key) => key !== '');
  return [...new Set(keys)];
}

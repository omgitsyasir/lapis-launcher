// The join verification code: ten Base32 characters (A-Z, 2-7) shown XXXXX-XXXXX.

import type { EngineError } from './types';

export const JOIN_CODE_LENGTH = 10;

export interface NormalisedCode {
  value: string;
  /** Why something typed was refused; the refused character is dropped. */
  hint?: string;
}

const ONE_HINT = "1 isn't used. Is it I or L?";
const OTHER_HINT = 'Only letters and the digits 2 to 7 are used.';

/** Upper-cases, drops spaces and dashes, maps 0 to O and 8 to B, refuses 1, 9 and the rest. */
export function normaliseJoinCode(input: string): NormalisedCode {
  let value = '';
  let hint: string | undefined;
  for (const raw of input.toUpperCase()) {
    if (raw === ' ' || raw === '-') continue;
    const char = raw === '0' ? 'O' : raw === '8' ? 'B' : raw;
    if (char === '1') hint = ONE_HINT;
    else if (!/^[A-Z2-7]$/.test(char)) hint = OTHER_HINT;
    else if (value.length < JOIN_CODE_LENGTH) value += char;
  }
  return hint ? { value, hint } : { value };
}

/** `ABCDEFGHJK` as `ABCDE-FGHJK`; a short value gets its dash only after the fifth character. */
export function formatJoinCode(input: string): string {
  const value = input.replace(/[\s-]+/g, '');
  return value.length > 5 ? `${value.slice(0, 5)}-${value.slice(5)}` : value;
}

export const isCompleteJoinCode = (value: string): boolean =>
  value.length === JOIN_CODE_LENGTH && /^[A-Z2-7]+$/.test(value);

/** The code as copied: no dash. */
export const copyableJoinCode = (code: string): string => normaliseJoinCode(code).value;

/** Milliseconds left as `m:ss`, never below 0:00. */
export function countdown(ms: number): string {
  const total = Math.max(0, Math.ceil(ms / 1000));
  return `${Math.floor(total / 60)}:${String(total % 60).padStart(2, '0')}`;
}

const ERROR_TEXT: Record<string, string> = {
  'identity.joinExpired': 'This request expired.',
  'identity.badGrant': "The approval couldn't be read. Start again.",
  'join.tooMany': 'Too many join requests are waiting. Cancel an old one or wait 15 minutes.',
  // Core cannot tell a wrong kit from a wrong passphrase, so one message covers both.
  'identity.badKit': "That kit or passphrase didn't work. Check both and try again.",
  'identity.weakPassphrase': 'Use a passphrase of at least 12 characters.',
};

/** The wording for an identity error; anything unlisted keeps the engine's own message. */
export const identityErrorText = (error: Pick<EngineError, 'code' | 'message'>): string =>
  ERROR_TEXT[error.code] ?? error.message;

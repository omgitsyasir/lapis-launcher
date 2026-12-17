// Friendly wording for the friends and profile errors, and the field errors of a refused document.

import type { EngineError } from './types';

const TEXT: Record<string, string> = {
  'friends.unknown': 'That person is not in your friends list.',
  'friends.blocked': 'You have blocked this person. Unblock them first.',
  'invite.expired': 'That invitation has expired. Ask for a new one.',
  'invite.used': 'That invitation was already used. Ask for a new one.',
  'invite.invalid': 'That invitation is not valid.',
  'friends.noTransport': 'Friends cannot reach each other until the friends extension is installed and running.',
  'friends.tooLarge': 'That is too large to send to a friend.',
  'identity.none': 'Set up your identity first.',
  'identity.keyMissing': 'The key for your identity is missing from this device, so Lapis cannot use that identity here.',
  'identity.keychain': "Your identity key could not be read from this device's keychain.",
  'document.invalid': 'Some of those details are not allowed.',
  'document.tooLarge': 'That profile is too large.',
  'document.badSignature': 'That document could not be verified.',
  'document.stale': 'A newer version of that document already exists.',
  'avatar.unknown': 'That picture is not available.',
  'avatar.invalid': 'That picture is not a PNG or WebP of at most 512 x 512 and 256 KiB.',
  'avatar.tooLarge': 'That picture is still too large after shrinking it.',
  'avatar.unreadable': 'That picture could not be read.',
  'identity.unavailable': 'This version of Lapis has no user identity yet.',
};

export interface TransportFailedView {
  text: string;
  /** Whether trying again can help. */
  retry: boolean;
  /** The extension's own code, for Details only. */
  detail: string | null;
}

/** `friends.transportFailed` with core's `data {code, retryable}`. */
export function transportFailedView(error: { data?: unknown }): TransportFailedView {
  const data = error.data as { code?: unknown; retryable?: unknown } | null | undefined;
  const retry = data?.retryable === true;
  return {
    text: retry
      ? 'Could not reach your friend right now. Try again in a moment.'
      : 'The friends extension could not do this.',
    retry,
    detail: typeof data?.code === 'string' ? data.code : null,
  };
}

/** The wording for an error; anything unlisted keeps the engine's own message. */
export function friendErrorText(error: Pick<EngineError, 'code' | 'message'> & { data?: unknown }): string {
  if (error.code === 'friends.transportFailed') return transportFailedView(error).text;
  if (error.code === 'avatar.unreadable' && error.message) return error.message;
  return TEXT[error.code] ?? error.message;
}

const FIELD_TEXT: Record<string, string> = {
  '/displayName': 'A name is 1 to 64 characters.',
  '/statusText': 'A status is at most 140 characters.',
  '/accent': 'Pick one of the colours.',
  '/ttlSeconds': 'An invitation lasts from 1 minute to 7 days.',
};

/** A refused document's `data.paths` as messages, keyed by the path. */
export function documentFieldErrors(error: Pick<EngineError, 'code'> & { data?: unknown }): Record<string, string> {
  const data = error.data as { paths?: unknown } | null | undefined;
  const paths = Array.isArray(data?.paths) ? data.paths : [];
  const out: Record<string, string> = {};
  for (const path of paths) {
    if (typeof path === 'string' && FIELD_TEXT[path]) out[path] = FIELD_TEXT[path];
  }
  return out;
}

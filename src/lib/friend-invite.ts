// The launcher side of friend invites. Core owns the link text (`lapis://friend?v=1&i=...`):
// it is shown and copied as core gives it, never built here. The link scheme is not registered
// with the OS, so a link is pasted, never clicked.

import { MAX_INVITE_TTL_SECONDS } from './friends-types.ts';

export const INVITE_TTL_OPTIONS = [
  { seconds: 3600, label: '1 hour' },
  { seconds: 86_400, label: '1 day' },
  { seconds: MAX_INVITE_TTL_SECONDS, label: '7 days' },
];

export const DEFAULT_INVITE_TTL_SECONDS = 86_400;
export const MAX_INVITE_CHARS = 4096;

const PAIRING_TEXT = 'That is a device pairing link, not a friend invite.';

/** The text to hand to core's `accept_invite`: trimmed, and refused here when it is plainly not an invite. */
export function parseInvite(input: string): { text: string } | { error: string } {
  const text = input.trim();
  if (text === '') return { error: 'Paste an invite link or code first.' };
  if (text.length > MAX_INVITE_CHARS) return { error: 'That is too long to be an invite.' };
  if (/^lapis:\/\/pair/i.test(text) || /^D-/i.test(text)) return { error: PAIRING_TEXT };
  if (/^lapis:\/\/friend/i.test(text)) return { text };
  if (/^[a-z][a-z0-9+.-]*:\/\//i.test(text)) return { error: 'That is not a friend invite.' };
  return { text };
}

const MINUTE = 60_000;
const HOUR = 60 * MINUTE;

/** "Expires in 23 h", "Expires in 5 min", "Expired". */
export function expiryText(expiresMs: number, now: number): string {
  const left = expiresMs - now;
  if (left <= 0) return 'Expired';
  if (left < MINUTE) return 'Expires in under a minute';
  if (left < HOUR) return `Expires in ${Math.floor(left / MINUTE)} min`;
  if (left < 48 * HOUR) return `Expires in ${Math.floor(left / HOUR)} h`;
  return `Expires in ${Math.floor(left / (24 * HOUR))} d`;
}

/** The accept dialog's memory of what it last sent, which holds the invite's one-time secret. */
export function createInviteSender<T>(accept: (input: string) => Promise<T>, busy: () => boolean) {
  let sent = '';
  const send = (input: string): Promise<T> | undefined => {
    if (busy()) return undefined;
    sent = input;
    return accept(input);
  };
  return {
    /** Undefined while a call is running: nothing was sent. */
    send,
    /** Repeats the last call, even if the box was edited since. */
    retry: (): Promise<T> | undefined => (sent === '' ? undefined : send(sent)),
    forget(): void {
      sent = '';
    },
  };
}

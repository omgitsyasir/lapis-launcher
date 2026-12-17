// The mock's own invites: made, listed and cancelled. Accepting one is in mock-friends.ts.

import { inviteText } from '../mock/friend-people.ts';
import {
  MAX_INVITE_TTL_SECONDS, MIN_INVITE_TTL_SECONDS, type FriendsApi, type InviteSummary,
} from '../friends-types.ts';
import type { EngineError } from '../types';
import { failTransport, type FriendsOptions } from './mock-friend-events.ts';

export interface MockInvitesOptions {
  options: FriendsOptions;
  needReady: () => Promise<void>;
  now: () => number;
}

export function createMockInvites(
  { options, needReady, now }: MockInvitesOptions,
): Pick<FriendsApi, 'createInvite' | 'invites' | 'cancelInvite'> {
  const open = new Map<string, InviteSummary & { payload: string }>();
  let made = 0;
  return {
    createInvite: async (ttlSeconds) => {
      await needReady();
      if (ttlSeconds < MIN_INVITE_TTL_SECONDS || ttlSeconds > MAX_INVITE_TTL_SECONDS) {
        throw {
          code: 'invite.invalid', message: 'An invitation lasts from 1 minute to 7 days.', data: { paths: ['/ttlSeconds'] },
        } satisfies EngineError;
      }
      failTransport(options);
      made += 1;
      const payload = `lapis-friend-own-${made}`;
      const createdAtMs = now();
      const summary = { inviteId: `invite-${made}`, createdAtMs, expiresAtMs: createdAtMs + ttlSeconds * 1000 };
      open.set(summary.inviteId, { ...summary, payload });
      return { inviteId: summary.inviteId, payload, text: inviteText(payload), expiresAtMs: summary.expiresAtMs };
    },
    invites: async () => {
      await needReady();
      return [...open.values()]
        .filter((item) => item.expiresAtMs > now())
        .map(({ inviteId, createdAtMs, expiresAtMs }) => ({ inviteId, createdAtMs, expiresAtMs }));
    },
    cancelInvite: async (inviteId) => {
      await needReady();
      open.delete(inviteId);
    },
  };
}

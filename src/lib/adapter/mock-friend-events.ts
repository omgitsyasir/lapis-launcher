// What `?friends=` asks of the mock, and the timers that deliver it. Timers have a `dispose()`
// like mock-join-approval.ts; `eventMs` keeps tests from waiting.

import { userIdFor } from '../mock/friend-people.ts';
import type { EngineError } from '../types';
import { sendFlagsFromSearch, type SendFlags } from './mock-friend-send.ts';

export interface FriendsOptions {
  /** No friends at all. */
  empty: boolean;
  /** A new request arrives. */
  incoming: boolean;
  /** The second Wren shares my Steam id; `shouldChange` is true (their device list is older). */
  collision: boolean;
  /** The same, but their device list is newer, so `shouldChange` is false. */
  collisionKeep: boolean;
  /** The offline Wren comes online. */
  live: boolean;
  /** `createInvite` and `acceptInvite` fail with `friends.noTransport`. */
  noTransport: boolean;
  /** `createInvite` and `acceptInvite` fail with `friends.transportFailed`, retryable (`busy`) or not. */
  transportFail: 'busy' | 'pair' | null;
  /** The send scenes (`send-one` to `sent`); all false by default. */
  send: SendFlags;
  /** Delay of the scripted events; default 2 s (`live` waits half as long again). */
  eventMs: number;
  /** Delay before an accepted invite becomes a friend; default 3 s. */
  acceptMs: number;
}

export const DEFAULT_EVENT_MS = 2_000;
export const DEFAULT_ACCEPT_MS = 3_000;

export function friendsOptionsFromSearch(search: string): FriendsOptions {
  const flags = new Set((new URLSearchParams(search).get('friends') ?? '').split(',').map((flag) => flag.trim()));
  return {
    empty: flags.has('empty'),
    incoming: flags.has('incoming'),
    collision: flags.has('collision'),
    collisionKeep: flags.has('collision-keep'),
    live: flags.has('live'),
    noTransport: flags.has('no-transport'),
    transportFail: flags.has('transport-fail-pair') ? 'pair' : flags.has('transport-fail') ? 'busy' : null,
    send: sendFlagsFromSearch(search),
    eventMs: DEFAULT_EVENT_MS,
    acceptMs: DEFAULT_ACCEPT_MS,
  };
}

/** What `createInvite` and `acceptInvite` fail with when the flags ask for it. */
export function failTransport({ noTransport, transportFail }: FriendsOptions): void {
  if (noTransport) throw { code: 'friends.noTransport', message: 'No friends extension is running.' } satisfies EngineError;
  if (!transportFail) return;
  const data =
    transportFail === 'busy'
      ? { code: 'friends.busy', retryable: true }
      : { code: 'friends.pair-failed', retryable: false };
  throw { code: 'friends.transportFailed', message: 'The friends extension failed.', data } satisfies EngineError;
}

/** What the timers do; the mock's friends implement it. */
export interface FriendsScene {
  incoming(): void;
  collision(keep: boolean): Promise<void>;
  live(): void;
}

/** Starts the scripted events; the returned function stops them. */
export function scheduleFriendEvents(options: FriendsOptions, scene: FriendsScene): () => void {
  const timers: ReturnType<typeof setTimeout>[] = [];
  const later = (ms: number, run: () => void) => void timers.push(setTimeout(run, ms));
  const { eventMs } = options;
  if (options.incoming) later(eventMs, () => scene.incoming());
  if (options.collision) later(eventMs, () => void scene.collision(false));
  if (options.collisionKeep) later(eventMs, () => void scene.collision(true));
  if (options.live) later(eventMs + eventMs / 2, () => scene.live());
  return () => timers.forEach(clearTimeout);
}

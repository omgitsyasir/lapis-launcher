// What `?friends=` asks of the mock, and the timers that deliver it. Timers have a `dispose()`
// like mock-join-approval.ts; `eventMs` keeps tests from waiting.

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
  /** Pip Lanternwright announces a key rotation. */
  rotation: boolean;
  /** The offline Wren comes online. */
  live: boolean;
  /** `createInvite` and `acceptInvite` fail with `friends.noTransport`. */
  noTransport: boolean;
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
    rotation: flags.has('rotation'),
    live: flags.has('live'),
    noTransport: flags.has('no-transport'),
    send: sendFlagsFromSearch(search),
    eventMs: DEFAULT_EVENT_MS,
    acceptMs: DEFAULT_ACCEPT_MS,
  };
}

/** What the timers do; the mock's friends implement it. */
export interface FriendsScene {
  incoming(): void;
  collision(keep: boolean): Promise<void>;
  rotation(): void;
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
  if (options.rotation) later(eventMs, () => scene.rotation());
  if (options.live) later(eventMs + eventMs / 2, () => scene.live());
  return () => timers.forEach(clearTimeout);
}

// What the `?friends=` send flags ask of the mock p2p daemon and the friends: who can be reached,
// which offers wait, which share is moving. Data is in mock/friend-send.ts. No timers here.

import { sendIncoming, sendLate, sendOutgoing, sendPeers } from '../mock/friend-send.ts';
import type { Friend, IncomingOffer, OutgoingOffer } from '../p2p-types';

export interface SendFlags {
  /** Tamsin Quillfeather has one device on the local network (the baseline). */
  sendOne: boolean;
  /** Tamsin has two: one on the local network, one through a relay. */
  sendMany: boolean;
  /** Tamsin's one device is disconnected. */
  sendOffline: boolean;
  /** Tamsin's device keeps dialing; Pip Lanternwright has no daemon entry at all. */
  sendNopath: boolean;
  /** A game offer from Tamsin's device waits for an answer. */
  offer: boolean;
  /** A second game offer from Tamsin's device arrives about 3 s after the service runs. */
  offerLater: boolean;
  /** A game share to Tamsin at 45% that runs on to 100%. */
  sending: boolean;
  /** The same share already at 100%. */
  sent: boolean;
}

export const NO_SEND: SendFlags = {
  sendOne: false, sendMany: false, sendOffline: false, sendNopath: false, offer: false, offerLater: false, sending: false, sent: false,
};

/** Reads the `?friends=` comma list; unknown values are ignored here as they are for the other flags. */
export function sendFlagsFromSearch(search: string): SendFlags {
  const flags = new Set((new URLSearchParams(search).get('friends') ?? '').split(',').map((flag) => flag.trim()));
  return {
    sendOne: flags.has('send-one'),
    sendMany: flags.has('send-many'),
    sendOffline: flags.has('send-offline'),
    sendNopath: flags.has('send-nopath'),
    offer: flags.has('offer'),
    offerLater: flags.has('offer-later'),
    sending: flags.has('sending'),
    sent: flags.has('sent'),
  };
}

export const anySend = (flags: SendFlags): boolean => Object.values(flags).some(Boolean);

/** What the mock p2p starts with under the flags; all empty and not enabled with none. */
export interface SendSeeds {
  /** Start `lapis-p2p` switched on (it still takes about a second to run). */
  enabled: boolean;
  friends: Friend[];
  incoming: IncomingOffer[];
  outgoing: OutgoingOffer[];
  /** Offers that arrive `lateMs` after the service runs (`offer-later`). */
  late: IncomingOffer[];
  lateMs: number;
  /** Pause between the steps of a seeded share that is still moving. */
  stepMs: number;
}

export const SEED_STEP_MS = 4000;
export const LATE_OFFER_MS = 3000;

export function sendSeeds(flags: SendFlags, stepMs = SEED_STEP_MS, lateMs = LATE_OFFER_MS): SendSeeds {
  const on = anySend(flags);
  return {
    enabled: on,
    friends: on ? sendPeers(flags) : [],
    incoming: sendIncoming(flags),
    outgoing: sendOutgoing(flags),
    late: sendLate(flags),
    lateMs,
    stepMs,
  };
}

export const NO_SEND_SEEDS: SendSeeds = sendSeeds(NO_SEND);

// Data for the send flags: the daemon's view of Tamsin's, Orla's and one Wren's devices, an offer
// from Tamsin, and a share to her. Every name and title is invented. Certificates carry no names, so
// the daemon holds none for the friends' devices and the launcher says "Device 1".

import type { SendFlags } from '../adapter/mock-friend-send.ts';
import type { FriendDevice, FriendState } from '../friends-types';
import type { Friend, IncomingOffer, OutgoingOffer } from '../p2p-types';
import { SEEN_DIRECT } from './friend-people.ts';

export const TAMSIN_DEVICE = 'TQF3K7M-LW2RXPA-9CBNH4D-ZE6Y1GU';
const SECOND_DEVICE = 'HX2PL9A-8MVKD3Q-RT5ZW7N-CJ4B6YE';
const ORLA_DEVICE = 'ORL5VBN-2KQJ8TX-M3HD9WF-PY7AC6R';
const WREN_DEVICE = 'WRN4D8C-6PTAH2M-KV9QXE3-BF5JS7L';
/** The daemon ids of the peers other than Tamsin, used only under a send flag. */
const PEER_IDS: Record<string, string> = { orla: ORLA_DEVICE, 'wren-a': WREN_DEVICE };
const SHARED_GAME = { id: 'tidewake', title: 'Tidewake', bytes: 27_900_000_000 };
const WEEK_MS = 7 * 24 * 3_600_000;

const any = (flags: SendFlags): boolean => Object.values(flags).some(Boolean);

const peer = (deviceId: string, state: string, transport: string | null, rttMillis: number | null): Friend =>
  ({ deviceId, name: '', role: 'restricted', state, transport, rttMillis });

/**
 * The devices the friends list carries for one person. Without a send flag every friend has the
 * one device the Friends page always had; with one, Tamsin's ids are daemon-style (TQF3K7M-…, and HX2PL9A-… for the second).
 */
export function devicesFor(key: string, state: FriendState, flags: SendFlags): FriendDevice[] {
  if (state !== 'friend') return [];
  const direct = SEEN_DIRECT.has(key);
  if (key !== 'tamsin' || !any(flags)) {
    const id = (any(flags) && PEER_IDS[key]) || `p2p-${key}`;
    return [{ deviceId: `device-${key}`, transportIds: [{ kind: 'p2p', id }], direct }];
  }
  const tamsin = [{ deviceId: 'device-tamsin', transportIds: [{ kind: 'p2p', id: TAMSIN_DEVICE }], direct }];
  const second = { deviceId: 'device-tamsin-2', transportIds: [{ kind: 'p2p', id: SECOND_DEVICE }], direct };
  return flags.sendMany && !flags.sendNopath && !flags.sendOffline ? [...tamsin, second] : tamsin;
}

/** The daemon's friends list for the scene, added to the default one. Pip has no entry on purpose. */
export function sendPeers(flags: SendFlags): Friend[] {
  const others = [ORLA_DEVICE, WREN_DEVICE].map((id) => peer(id, 'disconnected', null, null));
  if (flags.sendNopath) return [peer(TAMSIN_DEVICE, 'dialing', null, null), ...others];
  if (flags.sendOffline) return [peer(TAMSIN_DEVICE, 'disconnected', null, null), ...others];
  const first = peer(TAMSIN_DEVICE, 'connected-lan', 'lan', 4);
  return flags.sendMany ? [first, peer(SECOND_DEVICE, 'relayed', 'relay', 96), ...others] : [first, ...others];
}

/** A pending game offer from Tamsin's device; only the user's click ever answers it. */
export function sendIncoming(flags: SendFlags): IncomingOffer[] {
  if (!flags.offer) return [];
  return [{
    offerId: 'offer-friend-game-1',
    from: { deviceId: TAMSIN_DEVICE, name: 'Tamsin’s desktop' },
    kind: 'game',
    state: 'pending',
    receivedAt: new Date().toISOString(),
    summary: { title: 'Moorhen Meadow', canonicalId: 'local:moorhen-meadow', sizeBytes: 2_100_000_000, fileCount: 960 },
    error: null,
  }];
}

/** A share of an installed game to Tamsin: 45% for `sending`, finished for `sent`. */
export function sendOutgoing(flags: SendFlags): OutgoingOffer[] {
  if (!flags.sending && !flags.sent) return [];
  const at = Date.now();
  return [{
    share: `share-${SHARED_GAME.id}`,
    kind: 'game',
    title: SHARED_GAME.title,
    gameId: SHARED_GAME.id,
    extensionId: null,
    version: null,
    withdrawn: false,
    withdrawnReason: null,
    friends: [{
      deviceId: TAMSIN_DEVICE,
      name: null,
      offeredAt: new Date(at).toISOString(),
      expiresAt: new Date(at + WEEK_MS).toISOString(),
      bytesTotal: SHARED_GAME.bytes,
      bytesDone: flags.sent ? SHARED_GAME.bytes : Math.round(SHARED_GAME.bytes * 0.45),
    }],
  }];
}

/** A game offer that arrives after load (`offer-later`); it waits for a click like any other. */
export function sendLate(flags: SendFlags): IncomingOffer[] {
  if (!flags.offerLater) return [];
  return [{
    offerId: 'offer-friend-game-2',
    from: { deviceId: TAMSIN_DEVICE, name: 'Tamsin’s desktop' },
    kind: 'game',
    state: 'pending',
    receivedAt: new Date().toISOString(),
    summary: { title: 'Heron Hollow', canonicalId: 'local:heron-hollow', sizeBytes: 1_400_000_000, fileCount: 520 },
    error: null,
  }];
}

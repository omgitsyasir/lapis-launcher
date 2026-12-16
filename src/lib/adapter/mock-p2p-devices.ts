// The "Add my device" half of the mock lapis-p2p. Device and friend pairing sessions are kept apart:
// a friend session never promotes anyone, and a device code is refused in the friend flow.

import { MOCK_INVITE, MOCK_PAIR_CODE } from '../mock/p2p.ts';
import type {
  DeviceLinkResult, DeviceMember, Friend, P2pApi, P2pDevice, PairingInfo,
} from '../p2p-types';
import { failP2p, type P2pContext } from './mock-p2p.ts';

const PAIR_MS = 800;
const CODE_MS = 5 * 60_000;
const MARK = 'D-';
const URI_MARK = 'kind=device';
const MEMBER_STATES = ['ok', 'behind', 'offline', 'stuck'];

const wait = (ms: number) => new Promise((done) => setTimeout(done, ms));

/** Whether the text is a device code (`D-...`) or a device invite link (`...kind=device`). */
export function isDeviceCode(input: string): boolean {
  const text = input.trim();
  const query = text.split('?')[1];
  return text.slice(0, MARK.length).toUpperCase() === MARK
    || (query !== undefined && query.split('&').includes(URI_MARK));
}

/** The daemon's own code inside a device code. */
function unmark(input: string): string {
  const text = input.trim();
  return text.slice(0, MARK.length).toUpperCase() === MARK ? text.slice(MARK.length) : text;
}

export type MockDevices = Pick<
  P2pApi,
  | 'p2pDevicePairStart' | 'p2pDevicePairAccept' | 'p2pDevicePairCancel' | 'p2pDeviceFinishLinking'
  | 'p2pDevices' | 'p2pDeviceUnlink' | 'p2pDeviceRemove' | 'p2pDeviceMembers' | 'p2pDeviceSyncRepair'
> & {
  /** Test hook: the other device completes the pair for this session. `null` for an unknown session. */
  peerPaired: (sessionId: string) => P2pDevice | null;
  forgetFriend: (deviceId: string) => void;
  /** Test hook: the engine device ids `p2pDeviceRemove` was asked to forget. */
  forgotten: () => string[];
};

export function createMockDevices(context: P2pContext, empty: boolean): MockDevices {
  const { friends, emitP2p, requireRunning } = context;
  const sessions = new Map<string, PairingInfo>();
  const linked: (Friend & { engineDeviceId: string | null })[] = [];
  /** Paired as a device but not promoted: still in `friends`, still `restricted`. */
  const unfinished = new Set<string>();
  /** Engine device ids a removal asked to forget. */
  const forgotten: string[] = [];
  let sessionCount = 0;
  let pairedCount = 0;

  if (!empty) {
    linked.push({
      deviceId: 'MOCK-DEVICE-DECK', name: 'Steam Deck', role: 'full', state: 'connected-lan',
      transport: 'lan', rttMillis: 3, engineDeviceId: 'dev-deck',
    });
    friends.push({
      deviceId: 'MOCK-DEVICE-LAPTOP', name: 'Laptop', role: 'restricted', state: 'connected-wan',
      transport: 'quic', rttMillis: 41,
    });
    unfinished.add('MOCK-DEVICE-LAPTOP');
  }

  const changed = () => emitP2p({ type: 'friendsChanged' });
  const view = (item: Friend): Friend => ({
    deviceId: item.deviceId, name: item.name, role: item.role, state: item.state,
    transport: item.transport, rttMillis: item.rttMillis,
  });
  const notFriend = () => failP2p('p2p.not-friend', 'That is not a paired device.');

  function promote(friend: Friend, engineDeviceId: string | null = null): P2pDevice {
    const at = friends.findIndex((item) => item.deviceId === friend.deviceId);
    if (at >= 0) friends.splice(at, 1);
    unfinished.delete(friend.deviceId);
    linked.push({ ...friend, role: 'full', engineDeviceId });
    return { ...view(friend), role: 'full', linking: false };
  }

  function newPeer(name: string | undefined): Friend {
    pairedCount += 1;
    return {
      deviceId: `MOCK-DEVICE-PAIRED-${pairedCount}`, name: name?.trim() || `My device ${pairedCount}`,
      role: 'restricted', state: 'connected-lan', transport: 'lan', rttMillis: 5,
    };
  }

  function result(device: Friend, promoted: boolean): DeviceLinkResult {
    return { device: view(device), promoted, syncExtension: 'ready' };
  }

  return {
    p2pDevicePairStart: async (mode) => {
      requireRunning();
      sessionCount += 1;
      const info: PairingInfo = {
        sessionId: `mock-device-pair-${sessionCount}`,
        mode,
        code: mode === 'code' ? `${MARK}${MOCK_PAIR_CODE}` : null,
        uri: mode === 'invite' ? `${MOCK_INVITE}&${URI_MARK}` : null,
        expiresAt: new Date(Date.now() + CODE_MS).toISOString(),
      };
      sessions.set(info.sessionId, info);
      return structuredClone(info);
    },
    p2pDevicePairAccept: async (codeOrUri, name) => {
      requireRunning();
      if (!isDeviceCode(codeOrUri)) {
        failP2p('p2p.notADeviceCode', 'This is a friend code. To add a friend, use the Friends view.');
      }
      await wait(PAIR_MS);
      if (unmark(codeOrUri).toLowerCase().startsWith('wrong') || !unmark(codeOrUri)) {
        failP2p('p2p.wrong-code', 'That code did not match.');
      }
      const peer = newPeer(name);
      // A name starting with "fail" makes the promotion fail, to show the unfinished state.
      if (name?.trim().toLowerCase().startsWith('fail')) {
        friends.push(peer);
        unfinished.add(peer.deviceId);
        changed();
        return result(peer, false);
      }
      const device = promote(peer);
      emitP2p({ type: 'pairing', ok: true, message: `Linked ${device.name}. It now syncs with this device.` });
      changed();
      return result(device, true);
    },
    p2pDevicePairCancel: async (sessionId) => void sessions.delete(sessionId),
    p2pDeviceFinishLinking: async (deviceId) => {
      requireRunning();
      const friend = friends.find((item) => item.deviceId === deviceId);
      if (!unfinished.has(deviceId) || !friend) {
        return failP2p('p2p.notADevicePair', 'That device was not paired as one of yours.');
      }
      const device = promote(friend);
      changed();
      return result(device, true);
    },
    p2pDevices: async () => {
      requireRunning();
      const own = linked.map((item): P2pDevice => ({ ...view(item), linking: false }));
      const waiting = friends
        .filter((item) => unfinished.has(item.deviceId))
        .map((item): P2pDevice => ({ ...view(item), linking: true }));
      return structuredClone([...own, ...waiting]);
    },
    p2pDeviceUnlink: async (deviceId) => {
      requireRunning();
      const at = linked.findIndex((item) => item.deviceId === deviceId);
      if (at < 0) return notFriend();
      const [gone] = linked.splice(at, 1);
      friends.push({ ...view(gone), role: 'restricted' });
      changed();
    },
    p2pDeviceRemove: async (deviceId, engineDeviceId) => {
      requireRunning();
      const own = linked.findIndex((item) => item.deviceId === deviceId);
      const waiting = friends.findIndex((item) => item.deviceId === deviceId && unfinished.has(item.deviceId));
      if (own < 0 && waiting < 0) {
        return failP2p('p2p.notADevicePair', 'That device was not paired as one of yours.');
      }
      if (own >= 0) linked.splice(own, 1);
      else friends.splice(waiting, 1);
      unfinished.delete(deviceId);
      if (engineDeviceId) forgotten.push(engineDeviceId);
      changed();
    },
    p2pDeviceSyncRepair: async () => {
      requireRunning();
      return 'ready';
    },
    // The first device is up to date; the ones paired after it show the other states in turn.
    p2pDeviceMembers: async () => structuredClone(linked.map((item, at): DeviceMember => {
      const state = MEMBER_STATES[at % MEMBER_STATES.length] ?? 'ok';
      return {
        deviceId: item.deviceId, name: item.name, role: item.role, online: state !== 'offline',
        engineDeviceId: item.engineDeviceId, state,
        lastPullAt: new Date(Date.now() - (state === 'stuck' ? 3 * 3_600_000 : 120_000)).toISOString(),
      };
    })),
    peerPaired: (sessionId) => {
      if (!sessions.delete(sessionId)) return null;
      const device = promote(newPeer(undefined));
      changed();
      return structuredClone(device);
    },
    forgotten: () => [...forgotten],
    forgetFriend: (deviceId) => {
      unfinished.delete(deviceId);
    },
  };
}

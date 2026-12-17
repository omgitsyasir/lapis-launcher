// The status, pairing and friends half of the mock lapis-p2p. The extension is "installed" but off
// until enabled; running follows about a second later, as the real daemon does.

import {
  MOCK_DEVICE_ID, MOCK_DEVICE_NAME, MOCK_INVITE, MOCK_PAIR_CODE, mockFriends, mockIncoming,
} from '../mock/p2p.ts';
import type { Friend, P2pApi, P2pEvent, P2pState, P2pStatus, PairingInfo } from '../p2p-types';
import type {
  EngineError, EngineEvent, ExtensionsOverview, GameEntity, InstalledExtension, TransferJob,
} from '../types';
import { createMockDevices, isDeviceCode } from './mock-p2p-devices.ts';
import { NO_SEND_SEEDS, type SendSeeds } from './mock-friend-send.ts';
import { createMockOffers } from './mock-p2p-offers.ts';

const START_MS = 1000;
const PAIR_MS = 800;
const CODE_MS = 5 * 60_000;

export interface P2pHost {
  games: () => GameEntity[];
  game: (id: string) => GameEntity;
  jobs: () => TransferJob[];
  overview: ExtensionsOverview;
  emit: (event: EngineEvent) => void;
  installFile: (path: string) => Promise<InstalledExtension>;
}

/** What the offers half needs of the half that owns the state. */
export interface P2pContext {
  host: P2pHost;
  friends: Friend[];
  emitP2p: (event: P2pEvent) => void;
  requireRunning: () => void;
}

export const failP2p = (code: string, message: string): never => {
  throw { code, message } satisfies EngineError;
};
const wait = (ms: number) => new Promise((done) => setTimeout(done, ms));

export function createMockP2p(
  host: P2pHost,
  empty: boolean,
  /** The send scenes of `?friends=`; none by default. */
  seeds: SendSeeds = NO_SEND_SEEDS,
): {
  api: P2pApi;
  sync: () => void;
  peerPaired: (sessionId: string) => Friend | null;
  /** Engine device ids that device removals asked to forget. */
  forgotten: () => string[];
  /** Whether the mock service is up; the connection mock reports its status from it. */
  running: () => boolean;
} {
  const handlers = new Set<(event: P2pEvent) => void>();
  const sessions = new Map<string, PairingInfo>();
  let state: P2pState = 'unavailable';
  let deviceName = MOCK_DEVICE_NAME;
  let paired = 0;
  let sessionCount = 0;
  let starting: ReturnType<typeof setTimeout> | null = null;
  const friends: Friend[] = empty ? [] : [...mockFriends(), ...seeds.friends];

  const extension = () => host.overview.extensions.find((item) => item.id === 'lapis-p2p');
  const emitP2p = (event: P2pEvent) =>
    setTimeout(() => handlers.forEach((handler) => handler(structuredClone(event))), 0);
  const requireRunning = () => {
    if (state !== 'running') failP2p('p2p.daemon-unavailable', 'The peer-to-peer service is not running.');
  };

  function status(): P2pStatus {
    const found = extension();
    const live = state === 'running';
    return {
      state,
      detail: state === 'starting' ? 'Starting the background service.' : null,
      deviceId: live ? MOCK_DEVICE_ID : null,
      deviceName: live ? deviceName : null,
      version: live ? '0.1.0' : null,
      installed: found !== undefined,
      enabled: found?.enabled === true,
    };
  }

  /** Games can be sent only while the service runs. */
  function shareable(): void {
    for (const item of host.games()) {
      item.capabilities.canShareP2P =
        state === 'running' && ['Installed', 'Running', 'Suspended'].includes(item.state);
    }
  }

  function change(next: P2pState): void {
    state = next;
    shareable();
    if (next === 'running' && !empty) {
      // Offers that arrive after load; each comes once, the first time the service runs.
      const late = seeds.late.splice(0);
      if (late.length) setTimeout(() => late.forEach(arrive), seeds.lateMs);
    }
    emitP2p({ type: 'statusChanged', status: status() });
  }

  /** Follows the extension's switch, whoever flipped it. */
  function sync(): void {
    const on = extension()?.enabled === true;
    if (on && state === 'unavailable') {
      change('starting');
      starting = setTimeout(() => {
        starting = null;
        if (state === 'starting') change('running');
      }, START_MS);
    } else if (!on && state !== 'unavailable') {
      if (starting) clearTimeout(starting);
      starting = null;
      change('unavailable');
    }
  }

  const context: P2pContext = { host, friends, emitP2p, requireRunning };
  // A send scene starts with the service switched on; `sync()` runs it on the first status read.
  const switchedOn = extension();
  if (seeds.enabled && !empty && switchedOn) switchedOn.enabled = true;
  const { forgetFriend, arrive, ...offerApi } = createMockOffers(
    context, empty ? [] : [...mockIncoming(), ...seeds.incoming], empty ? [] : seeds.outgoing, seeds.stepMs,
  );
  const { peerPaired: devicePaired, forgetFriend: forgetDevice, forgotten, ...deviceApi } =
    createMockDevices(context, empty);

  const api: P2pApi = {
    ...offerApi,
    ...deviceApi,
    p2pStatus: async () => {
      sync();
      return status();
    },
    p2pRetry: async () => status(),
    p2pSetEnabled: async (enabled) => {
      const found = extension() ?? failP2p('p2p.not-installed', 'The peer-to-peer extension is not installed.');
      if (enabled && found.problem !== null) failP2p('extension.notUsable', found.problem);
      found.enabled = enabled;
      host.emit({ type: 'extensionsChanged' });
      sync();
    },
    p2pSetDeviceName: async (name) => {
      deviceName = name.trim() || MOCK_DEVICE_NAME;
      emitP2p({ type: 'statusChanged', status: status() });
    },
    p2pForgetDevice: async () => {
      if (state !== 'unavailable') failP2p('p2p.running', 'Turn peer-to-peer off first.');
      friends.splice(0);
      deviceName = MOCK_DEVICE_NAME;
    },
    p2pPairStart: async (mode) => {
      requireRunning();
      sessionCount += 1;
      const info: PairingInfo = {
        sessionId: `mock-pair-${sessionCount}`,
        mode,
        code: mode === 'code' ? MOCK_PAIR_CODE : null,
        uri: mode === 'invite' ? MOCK_INVITE : null,
        expiresAt: new Date(Date.now() + CODE_MS).toISOString(),
      };
      sessions.set(info.sessionId, info);
      return structuredClone(info);
    },
    p2pPairAccept: async (codeOrUri, name) => {
      requireRunning();
      if (isDeviceCode(codeOrUri)) {
        failP2p('p2p.deviceCode', 'This code links your own device; open Settings > Devices.');
      }
      await wait(PAIR_MS);
      if (codeOrUri.trim().toLowerCase().startsWith('wrong') || !codeOrUri.trim()) {
        return failP2p('p2p.wrong-code', 'That code did not match.');
      }
      paired += 1;
      const friend: Friend = {
        deviceId: `MOCK-FRIEND-PAIRED-${paired}`,
        name: name?.trim() || `Friend ${paired}`,
        role: 'restricted',
        state: 'connected-wan',
        transport: 'quic',
        rttMillis: 38,
      };
      friends.push(friend);
      emitP2p({ type: 'pairing', ok: true, message: `Paired with ${friend.name}.` });
      emitP2p({ type: 'friendsChanged' });
      return structuredClone(friend);
    },
    p2pPairCancel: async (sessionId) => void sessions.delete(sessionId),
    p2pFriends: async () => {
      requireRunning();
      return structuredClone(friends);
    },
    p2pRenameFriend: async (deviceId, name) => {
      requireRunning();
      const friend = friends.find((item) => item.deviceId === deviceId);
      if (!friend) failP2p('p2p.not-friend', 'That device is not one of your friends.');
      else friend.name = name.trim() || friend.name;
      emitP2p({ type: 'friendsChanged' });
    },
    p2pRemoveFriend: async (deviceId) => {
      requireRunning();
      const at = friends.findIndex((item) => item.deviceId === deviceId);
      if (at < 0) failP2p('p2p.not-friend', 'That device is not one of your friends.');
      friends.splice(at, 1);
      forgetFriend(deviceId);
      forgetDevice(deviceId);
      emitP2p({ type: 'friendsChanged' });
    },
    subscribeP2p: async (handler) => {
      handlers.add(handler);
      return () => void handlers.delete(handler);
    },
  };
  /** Test hook: the other device completes the pair for this session. A friend session adds a
   *  `restricted` friend and never promotes; only a device session adds a `full` device. */
  const peerPaired = (sessionId: string): Friend | null => {
    if (!sessions.delete(sessionId)) return devicePaired(sessionId);
    paired += 1;
    const friend: Friend = {
      deviceId: `MOCK-FRIEND-PAIRED-${paired}`, name: `Friend ${paired}`, role: 'restricted',
      state: 'connected-wan', transport: 'quic', rttMillis: 38,
    };
    friends.push(friend);
    emitP2p({ type: 'friendsChanged' });
    return structuredClone(friend);
  };
  return { api, sync, peerPaired, forgotten, running: () => state === 'running' };
}

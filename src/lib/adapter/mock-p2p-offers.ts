// The offers half of the mock lapis-p2p: what is sent, what arrives, and what installing does.

import type {
  IncomingOffer, OutgoingOffer, OutgoingFriend, P2pApi,
} from '../p2p-types';
import type { GameEntity, TransferJob } from '../types';
import { failP2p, type P2pContext } from './mock-p2p.ts';

const SEND_MS = 900;
const RECEIVE_MS = 1000;
const WEEK_MS = 7 * 24 * 3_600_000;
/** A game the preview treats as changed on disk since it was last checked. */
const DIRTY_GAME = 'neon-courier';
const PICKED_FOLDER = 'C:\\Games';

const wait = (ms: number) => new Promise((done) => setTimeout(done, ms));

export type MockOffers = Pick<
  P2pApi,
  | 'p2pOfferGame' | 'p2pOfferExtension' | 'p2pWithdraw' | 'p2pOutgoing' | 'p2pIncoming'
  | 'p2pAccept' | 'p2pDecline' | 'p2pInstallGame' | 'p2pInstallExtension' | 'pickLibraryFolder'
> & {
  forgetFriend: (deviceId: string) => void;
  /** An offer that arrives while the launcher runs; it stays pending. */
  arrive: (offer: IncomingOffer) => void;
};

/** `stepMs` paces a seeded share that is still moving; it starts when the service first answers. */
export function createMockOffers(
  context: P2pContext,
  seed: IncomingOffer[],
  outgoingSeed: OutgoingOffer[] = [],
  stepMs = SEND_MS * 4,
): MockOffers {
  const { host, friends, emitP2p, requireRunning } = context;
  const incoming: IncomingOffer[] = seed;
  const outgoing: OutgoingOffer[] = structuredClone(outgoingSeed);
  let moving = outgoing.flatMap((share) =>
    share.friends.filter((item) => (item.bytesDone ?? 0) < (item.bytesTotal ?? 0)).map((item) => [share, item.deviceId] as const),
  );
  let jobCount = 0;

  const offer = (id: string) =>
    incoming.find((item) => item.offerId === id) ?? failP2p('p2p.bad-offer', 'No such offer.');
  const touch = (target: IncomingOffer, state: IncomingOffer['state']) => {
    target.state = state;
    emitP2p({ type: 'incomingChanged' });
  };

  function recipients(ids: string[]): OutgoingFriend[] {
    const now = Date.now();
    return ids.map((deviceId) => {
      const friend = friends.find((item) => item.deviceId === deviceId);
      if (!friend) return failP2p('p2p.not-friend', 'That device is not one of your friends.');
      return {
        deviceId, name: friend.name || null, bytesDone: null, bytesTotal: null,
        offeredAt: new Date(now).toISOString(), expiresAt: new Date(now + WEEK_MS).toISOString(),
      };
    });
  }

  /** Adds the friends to the share, or opens it; a few bytes flow to the first one. */
  function upsert(share: Omit<OutgoingOffer, 'friends' | 'withdrawn' | 'withdrawnReason'>, to: OutgoingFriend[]) {
    const found = outgoing.find((item) => item.share === share.share);
    const target = found ?? { ...share, withdrawn: false, withdrawnReason: null, friends: [] };
    if (!found) outgoing.push(target);
    for (const friend of to) {
      target.friends = [...target.friends.filter((item) => item.deviceId !== friend.deviceId), friend];
    }
    emitP2p({ type: 'outgoingChanged' });
    const first = to[0];
    if (first && share.kind === 'game') void upload(target, first.deviceId);
  }

  /** Runs the share on to 100%: a share that is sent stays listed until it expires or is withdrawn. */
  async function upload(
    target: OutgoingOffer, deviceId: string, parts = [0.2, 0.45, 0.7, 1], pause = RECEIVE_MS,
  ): Promise<void> {
    for (const part of parts) {
      await wait(pause);
      const friend = target.friends.find((item) => item.deviceId === deviceId);
      if (!friend || !outgoing.includes(target)) return;
      friend.bytesTotal ??= 6_400_000_000;
      friend.bytesDone = Math.round(friend.bytesTotal * part);
      emitP2p({ type: 'outgoingChanged' });
    }
  }

  function addGame(summary: NonNullable<IncomingOffer['summary']>): GameEntity {
    const title = summary.title ?? 'Received game';
    const canonicalId = summary.canonicalId ?? `local:${title.toLowerCase().replace(/\W+/g, '-')}`;
    const game: GameEntity = {
      id: crypto.randomUUID(), canonicalId, title, state: 'Transferring', stateDetail: null,
      installDir: null, installOrigin: 'Transfer', installSizeBytes: summary.sizeBytes ?? null,
      metadata: { description: null, shortDescription: null, developers: [], genres: [] },
      artwork: { images: [] }, overlay: { layers: [] }, actions: [], savePaths: [],
      playtime: { devices: {} },
      capabilities: { canPlay: false, canUninstall: false, canConfigureOverlay: false, canShareP2P: false, setup: 'notInstalled' },
    };
    host.games().push(game);
    host.emit({ type: 'gameStateChanged', gameId: game.id, state: 'Transferring' });
    return game;
  }

  /** The transfer runs through the same events the engine's would. */
  function pushJob(game: GameEntity, total: number, destination: string): void {
    jobCount += 1;
    const at = new Date().toISOString();
    const job: TransferJob = {
      id: `p2p-job-${jobCount}`, kind: 'Swarm', state: 'Running', gameId: game.id,
      title: game.title, driverKey: 'p2p', sourceLabel: 'Friend', destination,
      steps: [], bytesDone: 0, bytesTotal: total, bytesPerSecond: 38_000_000,
      logTail: [], error: null, pendingCommit: null, attempt: 1, createdAt: at, updatedAt: at,
    };
    host.jobs().unshift(job);
    host.emit({ type: 'transferChanged', job });
    void run(job, game, destination);
  }

  async function run(job: TransferJob, game: GameEntity, destination: string): Promise<void> {
    for (const part of [0.3, 0.6, 0.9]) {
      await wait(RECEIVE_MS);
      Object.assign(job, { bytesDone: Math.round((job.bytesTotal ?? 0) * part), updatedAt: new Date().toISOString() });
      host.emit({ type: 'transferChanged', job: structuredClone(job) });
    }
    await wait(RECEIVE_MS);
    Object.assign(job, {
      state: 'Completed', bytesDone: job.bytesTotal ?? 0, bytesPerSecond: null,
      updatedAt: new Date().toISOString(),
    });
    host.emit({ type: 'transferChanged', job: structuredClone(job) });
    Object.assign(game, {
      state: 'Installed', installDir: `${destination}\\${game.title}`,
      actions: [{ name: 'Play', isPrimary: true, executable: 'Game.exe' }],
    });
    Object.assign(game.capabilities, { canPlay: true, canUninstall: true, canShareP2P: true, setup: 'ready' });
    host.emit({ type: 'gameStateChanged', gameId: game.id, state: 'Installed' });
  }

  return {
    arrive: (offer) => {
      incoming.push(structuredClone(offer));
      emitP2p({ type: 'incomingChanged' });
    },
    pickLibraryFolder: async () => PICKED_FOLDER,
    forgetFriend: (deviceId) => {
      for (const share of outgoing) share.friends = share.friends.filter((f) => f.deviceId !== deviceId);
      outgoing.splice(0, outgoing.length, ...outgoing.filter((share) => share.friends.length));
      incoming.splice(0, incoming.length, ...incoming.filter((item) => item.from.deviceId !== deviceId));
      emitP2p({ type: 'outgoingChanged' });
      emitP2p({ type: 'incomingChanged' });
    },
    p2pOfferGame: async (gameId, friendIds) => {
      requireRunning();
      const game = host.game(gameId);
      if (game.state === 'Running' || game.state === 'Suspended') {
        failP2p('p2p.game-running', 'Close the game first.');
      }
      if (game.overlay.layers.length) failP2p('p2p.overlay-present', 'An emulator is applied.');
      if (game.state !== 'Installed') failP2p('p2p.not-shareable', 'Only installed games can be shared.');
      await wait(SEND_MS);
      if (game.id === DIRTY_GAME) failP2p('p2p.files-changed', 'The game files changed.');
      upsert(
        { share: `share-${game.id}`, kind: 'game', title: game.title, gameId: game.id, extensionId: null, version: null },
        recipients(friendIds),
      );
    },
    p2pOfferExtension: async (extensionId, friendIds) => {
      requireRunning();
      const found = host.overview.extensions.find((item) => item.id === extensionId);
      if (!found || found.problem !== null) failP2p('p2p.not-shareable', 'Only working extensions can be shared.');
      upsert(
        {
          share: `share-ext-${extensionId}`, kind: 'extension', title: found?.displayName ?? extensionId,
          gameId: null, extensionId, version: found?.version ?? null,
        },
        recipients(friendIds),
      );
    },
    p2pWithdraw: async (share, friendId) => {
      requireRunning();
      const target = outgoing.find((item) => item.share === share);
      if (!target) return;
      if (friendId) target.friends = target.friends.filter((item) => item.deviceId !== friendId);
      if (!friendId || !target.friends.length) outgoing.splice(outgoing.indexOf(target), 1);
      emitP2p({ type: 'outgoingChanged' });
    },
    p2pOutgoing: async () => {
      requireRunning();
      for (const [share, deviceId] of moving) void upload(share, deviceId, [0.7, 0.9, 1], stepMs);
      moving = [];
      return structuredClone(
        outgoing.map((item) => {
          const game = item.gameId ? host.games().find((entry) => entry.id === item.gameId) : undefined;
          const paused = game && (game.state === 'Running' || game.overlay.layers.length > 0);
          return {
            ...item,
            withdrawn: paused === true,
            withdrawnReason: paused ? 'The game is running or has an emulator applied.' : null,
          };
        }),
      );
    },
    p2pIncoming: async () => {
      requireRunning();
      return structuredClone(incoming);
    },
    p2pAccept: async (offerId) => {
      requireRunning();
      const target = offer(offerId);
      if (target.state !== 'pending') failP2p('p2p.bad-offer', 'That offer was already answered.');
      touch(target, 'receiving');
      await wait(RECEIVE_MS);
      if (incoming.includes(target)) touch(target, 'ready');
    },
    p2pDecline: async (offerId) => {
      requireRunning();
      incoming.splice(incoming.indexOf(offer(offerId)), 1);
      emitP2p({ type: 'incomingChanged' });
    },
    p2pInstallGame: async (offerId, destination) => {
      requireRunning();
      const target = offer(offerId);
      if (target.kind !== 'game' || target.state !== 'ready') failP2p('p2p.bad-offer', 'It is not ready.');
      touch(target, 'installing');
      const summary = target.summary ?? {};
      pushJob(addGame(summary), summary.sizeBytes ?? 1e9, destination);
      await wait(SEND_MS);
      touch(target, 'done');
    },
    p2pInstallExtension: async (offerId) => {
      requireRunning();
      const target = offer(offerId);
      if (target.kind !== 'extension' || target.state !== 'ready') failP2p('p2p.bad-offer', 'It is not ready.');
      touch(target, 'installing');
      const total = 2_400_000;
      for (const part of [0.3, 0.7, 1]) {
        await wait(200);
        emitP2p({ type: 'extensionProgress', offerId, bytesDone: Math.round(total * part), bytesTotal: total });
      }
      const name = target.summary?.id ?? 'received-extension';
      try {
        const installed = await host.installFile(`C:\\Inbox\\${name}.zip`);
        touch(target, 'done');
        return installed;
      } catch (error) {
        touch(target, 'ready');
        throw error;
      }
    },
  };
}

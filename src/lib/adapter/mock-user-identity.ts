// The mock's P9 user identity: in memory, with the engine's error codes and events. Another
// device "approves" a join after a few seconds and the first datasets arrive one by one.

import {
  FIXTURE_CREATED_AT, FIXTURE_DEVICE_ID, FIXTURE_JOIN_CODE, FIXTURE_JOIN_KEY, FIXTURE_KIT_TEXT,
  FIXTURE_OTHER_DEVICE, FIXTURE_PASSPHRASE, FIXTURE_USER_ID, JOIN_EXPIRE_PREVIEW_MS,
  JOIN_LIFETIME_MS, MIN_PASSPHRASE,
} from '../mock/identity-fixtures.ts';
import type { EngineError, EngineEvent, GameEntity } from '../types';
import type {
  IdentityState, InitialDataset, InitialSyncStatus, JoinRequest, StoreIdEntry, StoreIdentityInput,
  UserIdentityApi,
} from '../user-identity-types';

import { DEFAULT_INCOMING_MS, createMockJoinApproval } from './mock-join-approval.ts';
import { createMockStoreMigration, type LegacyStore } from './mock-store-migration.ts';

const DATASETS: InitialDataset[] = ['identity', 'library', 'saves', 'friends'];

export interface MockIdentityOptions {
  emit: (event: EngineEvent) => void;
  initial: 'none' | 'ready';
  /** The join request runs out instead of being approved. */
  joinExpires?: boolean;
  /** Delay before the other device approves. */
  approveMs?: number;
  /** Gap between the initial datasets arriving. */
  stepMs?: number;
  /** How long an expiring request lives. */
  expireMs?: number;
  /** A device asks to join this ready identity (`?join=incoming`). */
  incoming?: boolean;
  /** That request runs out after a few seconds (`?join=incoming-expire`). */
  incomingExpires?: boolean;
  /** When it arrives, and how long it lives when it does not expire on purpose. */
  incomingMs?: number;
  incomingLifetimeMs?: number;
  /** `?legacy-store=1|fail`: this device's Steam id differs from the user's. */
  legacyStore?: LegacyStore;
  /** Gap between the steps of one game's migration. */
  migrateStepMs?: number;
  /** The library's games, for the migration plan. */
  games?: () => GameEntity[];
}

type SearchOptions = 'initial' | 'joinExpires' | 'incoming' | 'incomingExpires' | 'legacyStore';

/**
 * What `?identity=none|ready`, `?join=expire|incoming|incoming-expire` and `?legacy-store=1|fail`
 * ask for; anything else is `ready`, approved, with nothing incoming and nothing to migrate.
 */
export function identityOptionsFromSearch(search: string): Pick<MockIdentityOptions, SearchOptions> {
  const params = new URLSearchParams(search);
  const join = params.get('join');
  const legacy = params.get('legacy-store');
  return {
    initial: params.get('identity') === 'none' ? 'none' : 'ready',
    joinExpires: join === 'expire',
    incoming: join === 'incoming' || join === 'incoming-expire',
    incomingExpires: join === 'incoming-expire',
    legacyStore: legacy === 'fail' ? 'fail' : legacy === '1' ? 'ok' : 'none',
  };
}

/** What the mock has been told, for tests. */
export interface MockIdentityPeek {
  profileName: string | null;
  storeIds: StoreIdEntry[];
  storeIdentity: StoreIdentityInput | null;
}

const fail = (code: string, message: string): never => {
  throw { code, message } satisfies EngineError;
};

const squash = (text: string): string => text.replace(/[\s-]+/g, '').toUpperCase();

export function createMockUserIdentity(options: MockIdentityOptions): {
  api: UserIdentityApi;
  peek: () => MockIdentityPeek;
} {
  const { emit, approveMs = 5_000, stepMs = 1_000 } = options;
  const timers = new Set<ReturnType<typeof setTimeout>>();
  let request: JoinRequest | null = null;
  let done = new Set<InitialDataset>();
  let profileName: string | null = null;
  let storeIds: StoreIdEntry[] = [];
  let storeIdentity: StoreIdentityInput | null = null;
  let joined = false;

  const readyState = (): IdentityState => ({
    state: 'ready',
    userId: FIXTURE_USER_ID,
    fingerprint: FIXTURE_USER_ID.slice(0, 4).toUpperCase(),
    createdAt: FIXTURE_CREATED_AT,
    deviceId: FIXTURE_DEVICE_ID,
    devices: [
      { deviceId: FIXTURE_DEVICE_ID, name: 'This device', os: 'Windows', isThisDevice: true, via: [] },
      { ...FIXTURE_OTHER_DEVICE, isThisDevice: false, via: [] },
    ],
  });
  let current: IdentityState = options.initial === 'ready' ? readyState() : { state: 'none' };

  const later = (ms: number, run: () => void): void => {
    const timer = setTimeout(() => {
      timers.delete(timer);
      run();
    }, ms);
    timers.add(timer);
  };

  const approval = createMockJoinApproval({
    emit,
    isReady: () => current.state === 'ready',
    incomingMs: options.incoming ? (options.incomingMs ?? DEFAULT_INCOMING_MS) : null,
    lifetimeMs: options.incomingLifetimeMs ?? (options.incomingExpires ? JOIN_EXPIRE_PREVIEW_MS : JOIN_LIFETIME_MS),
  });
  const migration = createMockStoreMigration({
    emit,
    games: options.games ?? (() => []),
    legacy: options.legacyStore ?? 'none',
    stepMs: options.migrateStepMs ?? 400,
    joined: () => joined,
    own: () => ({ storeIds, storeIdentities: storeIdentity ? [storeIdentity] : [] }),
  });

  const becomeReady = (): IdentityState => {
    current = readyState();
    emit({ type: 'identityChanged', state: current.state });
    return structuredClone(current);
  };
  const needNone = (): void => {
    if (current.state === 'ready') fail('identity.exists', 'This device already has an identity.');
  };
  const needReady = (): void => {
    if (current.state !== 'ready') fail('identity.none', 'Set up your identity first.');
  };

  function simulateApproval(): void {
    if (options.joinExpires) return;
    later(approveMs, () => {
      if (!request) return;
      joined = true;
      becomeReady();
      DATASETS.forEach((dataset, index) =>
        later((index + 1) * stepMs, () => {
          done.add(dataset);
          emit({ type: 'initialSyncComplete', dataset });
        }),
      );
    });
  }

  const api: UserIdentityApi = {
    userIdentity: async () => structuredClone(current),
    createIdentity: async () => {
      needNone();
      return becomeReady();
    },
    beginJoin: async () => {
      needNone();
      const createdAtMs = Date.now();
      const lifetime = options.joinExpires ? (options.expireMs ?? JOIN_EXPIRE_PREVIEW_MS) : JOIN_LIFETIME_MS;
      request = {
        requestId: `join-${createdAtMs.toString(16)}`,
        deviceId: FIXTURE_DEVICE_ID,
        joinKey: FIXTURE_JOIN_KEY,
        code: FIXTURE_JOIN_CODE,
        name: 'This device',
        os: 'Windows',
        createdAtMs,
        expiresAtMs: createdAtMs + lifetime,
      };
      done = new Set();
      simulateApproval();
      return { ...request };
    },
    completeJoin: async (requestId) => {
      if (current.state === 'ready') return structuredClone(current);
      if (!request || request.requestId !== requestId) fail('join.stale', 'This request is no longer open.');
      if (request && Date.now() >= request.expiresAtMs) fail('identity.joinExpired', 'This request expired.');
      return structuredClone(current);
    },
    cancelJoin: async (requestId) => {
      if (request?.requestId !== requestId) return;
      request = null;
      timers.forEach(clearTimeout);
      timers.clear();
    },
    restoreIdentity: async (kit, passphrase) => {
      needNone();
      const text = typeof kit === 'string' ? kit : String.fromCharCode(...kit);
      if (squash(text) !== squash(FIXTURE_KIT_TEXT) || passphrase !== FIXTURE_PASSPHRASE) {
        fail('identity.badKit', 'That kit or passphrase did not work.');
      }
      return becomeReady();
    },
    exportRecoveryKit: async (passphrase) => {
      needReady();
      if (passphrase.length < MIN_PASSPHRASE) {
        fail('identity.weakPassphrase', `Use at least ${MIN_PASSPHRASE} characters.`);
      }
      return { bytes: [...new TextEncoder().encode(FIXTURE_KIT_TEXT)], text: FIXTURE_KIT_TEXT };
    },
    setProfileName: async (displayName) => {
      needReady();
      if (displayName.trim().length < 1 || displayName.length > 64) {
        fail('profile.invalid', 'A name is 1 to 64 characters.');
      }
      profileName = displayName;
    },
    setStoreId: async (namespace, id) => {
      needReady();
      storeIds = [...storeIds.filter((entry) => entry.namespace !== namespace), { namespace, id }];
    },
    setStoreIdentity: async (input) => {
      needReady();
      storeIdentity = { ...input };
    },
    initialSyncStatus: async (): Promise<InitialSyncStatus[]> =>
      DATASETS.map((dataset) => ({ dataset, done: done.has(dataset) })),
    ...approval.api,
    ...migration,
  };

  return {
    api,
    peek: () => ({ profileName, storeIds: structuredClone(storeIds), storeIdentity: storeIdentity && { ...storeIdentity } }),
  };
}

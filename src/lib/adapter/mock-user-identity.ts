// The mock's P9 user identity: in memory, with the engine's error codes and events.

import { FIXTURE_CREATED_AT, FIXTURE_DEVICE_ID, FIXTURE_USER_ID } from '../mock/identity-fixtures.ts';
import type { EngineError, EngineEvent, GameEntity } from '../types';
import type { IdentityState, StoreIdEntry, StoreIdentityInput, UserIdentityApi } from '../user-identity-types';

import { createMockStoreMigration, type LegacyStore } from './mock-store-migration.ts';

export interface MockIdentityOptions {
  emit: (event: EngineEvent) => void;
  initial: 'none' | 'ready';
  /** `?legacy-store=1|fail`: this device's Steam id differs from the user's. */
  legacyStore?: LegacyStore;
  /** Gap between the steps of one game's migration. */
  migrateStepMs?: number;
  /** The library's games, for the migration plan. */
  games?: () => GameEntity[];
}

type SearchOptions = 'initial' | 'legacyStore';

/**
 * What `?identity=none|ready` and `?legacy-store=1|fail` ask for; anything else is `ready` with
 * nothing to migrate.
 */
export function identityOptionsFromSearch(search: string): Pick<MockIdentityOptions, SearchOptions> {
  const params = new URLSearchParams(search);
  const legacy = params.get('legacy-store');
  return {
    initial: params.get('identity') === 'none' ? 'none' : 'ready',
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

export function createMockUserIdentity(options: MockIdentityOptions): {
  api: UserIdentityApi;
  peek: () => MockIdentityPeek;
} {
  const { emit } = options;
  let profileName: string | null = null;
  let storeIds: StoreIdEntry[] = [];
  let storeIdentity: StoreIdentityInput | null = null;

  const readyState = (): IdentityState => ({
    state: 'ready',
    userId: FIXTURE_USER_ID,
    fingerprint: FIXTURE_USER_ID.slice(0, 4).toUpperCase(),
    createdAt: FIXTURE_CREATED_AT,
    deviceId: FIXTURE_DEVICE_ID,
  });
  let current: IdentityState = options.initial === 'ready' ? readyState() : { state: 'none' };

  const migration = createMockStoreMigration({
    emit,
    games: options.games ?? (() => []),
    legacy: options.legacyStore ?? 'none',
    stepMs: options.migrateStepMs ?? 400,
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

  const api: UserIdentityApi = {
    userIdentity: async () => structuredClone(current),
    createIdentity: async () => {
      needNone();
      return becomeReady();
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
    ...migration,
  };

  return {
    api,
    peek: () => ({ profileName, storeIds: structuredClone(storeIds), storeIdentity: storeIdentity && { ...storeIdentity } }),
  };
}

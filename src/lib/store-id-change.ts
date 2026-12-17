// Setting the user's Steam id: claiming one for a new identity, and changing it by hand
// (Settings > Identity): parsing the id, picking a random one, and asking core whether any saves
// would have to move. Core before beta.12 cannot publish or move store ids.

import { NEEDS_CORE } from './pending-actions-logic.ts';
import { STEAM_NAMESPACE, accountIdFromSteamId64, chooseStoreId, steamId64FromAccountId } from './store-id.ts';
import { localAccountId, userSteam, type MigrationApi, type UserSteam } from './store-id-migration.ts';
import type { MigrationPlan } from './store-id-migration-types';

import type { PlayApi } from './play-types';
import type { UserIdentityApi } from './user-identity-types';

const STEAM_BASE = 76561197960265728n;
const ACCOUNT_SPAN = 1n << 32n;

export function parseSteamId64(input: string): { accountId: number; steamId64: string } | { error: string } {
  const text = input.trim();
  if (!/^\d{17}$/.test(text)) return { error: 'A Steam ID64 is 17 digits.' };
  const value = BigInt(text);
  if (value <= STEAM_BASE || value >= STEAM_BASE + ACCOUNT_SPAN) {
    return { error: 'That is not the ID of a personal Steam account.' };
  }
  return { accountId: accountIdFromSteamId64(text), steamId64: text };
}

const secureRandom = (): number => crypto.getRandomValues(new Uint32Array(1))[0]! / ACCOUNT_SPAN_NUMBER;
const ACCOUNT_SPAN_NUMBER = 2 ** 32;

/** A 32-bit account id, never 0 and never one of `avoid` (account ids as decimal strings). */
export function randomAccountId(avoid: ReadonlySet<string>, random: () => number = secureRandom): number {
  for (;;) {
    const id = Math.floor(random() * ACCOUNT_SPAN_NUMBER);
    if (id > 0 && !avoid.has(String(id))) return id;
  }
}

const isNeedsCore = (error: unknown): boolean => (error as { code?: unknown } | null)?.code === NEEDS_CORE;

/**
 * The store id of a new identity (an emulator identity the user chose keeps its id). A core that
 * cannot publish it yet leaves that step out; the path values are set either way.
 */
export async function claimStoreId(
  api: Pick<UserIdentityApi, 'setStoreId' | 'setStoreIdentity'> & Pick<PlayApi, 'getIdentity'>,
  userId: string,
): Promise<void> {
  const steam = await api.getIdentity().catch(() => null);
  const { accountId, steamId64 } = chooseStoreId(steam, userId);
  try {
    await api.setStoreId(STEAM_NAMESPACE, String(accountId));
  } catch (caught) {
    if (!isNeedsCore(caught)) throw caught;
  }
  await api.setStoreIdentity({ platform: STEAM_NAMESPACE, userId: steamId64, accountId: String(accountId) });
}

/** The plain Steam identity save, name and language kept: no store id, no saves moved. */
export async function saveLocalSteamId(
  api: Pick<PlayApi, 'getIdentity' | 'setIdentity'>,
  user: UserSteam,
): Promise<void> {
  const current = await api.getIdentity();
  await api.setIdentity({ ...current, steamId64: user.steamId64, generated: false });
}

export type SteamChangePlan =
  | { kind: 'same' }
  | { kind: 'invalid'; message: string }
  | { kind: 'apply'; user: UserSteam }
  /** Core cannot compare or move saves yet: change the id on this device only. */
  | { kind: 'local'; user: UserSteam }
  | { kind: 'pending'; plan: MigrationPlan; user: UserSteam };

export async function planSteamChange(api: MigrationApi, steamId64: string): Promise<SteamChangePlan> {
  const parsed = parseSteamId64(steamId64);
  if ('error' in parsed) return { kind: 'invalid', message: parsed.error };
  const local = localAccountId(await api.getIdentity().catch(() => null));
  const user: UserSteam = { accountId: String(parsed.accountId), steamId64: steamId64FromAccountId(parsed.accountId) };
  try {
    const old = userSteam(await api.storeIds())?.accountId ?? local;
    if (old === user.accountId) return { kind: 'same' };
    if (old === null) return { kind: 'apply', user };
    const plan = await api.planStoreIdMigration(STEAM_NAMESPACE, old, user.accountId);
    return plan.games.length === 0 ? { kind: 'apply', user } : { kind: 'pending', plan, user };
  } catch (caught) {
    if (!isNeedsCore(caught)) throw caught;
    return local === user.accountId ? { kind: 'same' } : { kind: 'local', user };
  }
}

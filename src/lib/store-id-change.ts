// Changing the Steam id by hand (Settings > Identity): parsing it, picking a random one and
// saving it on this device. Saves are not moved: the pinned core cannot do that.

import { accountIdFromSteamId64, steamId64FromAccountId } from './store-id.ts';
import type { PlayApi } from './play-types';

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

/** Saves the new id, the name and language kept. */
export async function changeSteamId(
  api: Pick<PlayApi, 'getIdentity' | 'setIdentity'>,
  input: string,
): Promise<{ kind: 'invalid'; message: string } | { kind: 'applied' }> {
  const parsed = parseSteamId64(input);
  if ('error' in parsed) return { kind: 'invalid', message: parsed.error };
  const current = await api.getIdentity();
  const steamId64 = steamId64FromAccountId(parsed.accountId);
  await api.setIdentity({ ...current, steamId64, generated: false });
  return { kind: 'applied' };
}

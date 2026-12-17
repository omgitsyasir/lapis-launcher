// The user's store id (contract P9-core-04): the 32-bit account id the host derives, and the
// Steam ID 64 built on it. Core keeps the account id as `id` and compares only that.

export const STEAM_NAMESPACE = 'steam';
const STEAM_BASE = 76561197960265728n;
const ALPHABET = 'abcdefghijklmnopqrstuvwxyz234567';
const LOW_32 = 0xffffffffn;

/** The first 32 bits of the Base32 (RFC 4648, lower-case) decoded user id; never 0. */
export function accountIdFromUserId(userId: string): number {
  let bits = 0n;
  for (const char of userId.toLowerCase().slice(0, 7)) {
    const at = ALPHABET.indexOf(char);
    if (at < 0) throw new Error(`Not a Base32 character: ${char}`);
    bits = (bits << 5n) | BigInt(at);
  }
  // Seven characters hold 35 bits; the first 32 are the top ones.
  const id = Number((bits >> 3n) & LOW_32);
  return id === 0 ? 1 : id;
}

/** The Steam ID 64 of a 32-bit account id, as a decimal string. */
export const steamId64FromAccountId = (accountId: number): string =>
  (STEAM_BASE + BigInt(accountId)).toString();

/** The low 32 bits of a Steam ID 64. */
export const accountIdFromSteamId64 = (steamId64: string): number =>
  Number(BigInt(steamId64) & LOW_32);

export interface StoreChoice {
  accountId: number;
  steamId64: string;
}

/**
 * An emulator Steam identity the user already has (not the default made on first use) keeps its
 * id: nothing is renamed. Otherwise the id is derived from the user id.
 */
export function chooseStoreId(
  steam: { steamId64: string; generated: boolean } | null,
  userId: string,
): StoreChoice {
  if (steam && !steam.generated) {
    return { accountId: accountIdFromSteamId64(steam.steamId64), steamId64: steam.steamId64 };
  }
  const accountId = accountIdFromUserId(userId);
  return { accountId, steamId64: steamId64FromAccountId(accountId) };
}

/** This device's emulator Steam account id (the low 32 bits), or null when it has none. */
export function localAccountId(steam: { steamId64: string } | null): string | null {
  if (!steam) return null;
  try {
    return String(accountIdFromSteamId64(steam.steamId64));
  } catch {
    return null;
  }
}

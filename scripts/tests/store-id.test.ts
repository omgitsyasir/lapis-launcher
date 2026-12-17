import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  accountIdFromSteamId64, accountIdFromUserId, chooseStoreId, steamId64FromAccountId,
} from '../../src/lib/store-id.ts';

test('account id: the first 32 bits of the Base32 user id', () => {
  // 'aaaaaaa' is all zero bits: never 0, so 1.
  assert.equal(accountIdFromUserId('aaaaaaa' + 'a'.repeat(45)), 1);
  // '7' is 31 (11111): seven of them are 35 one bits, the top 32 are all ones.
  assert.equal(accountIdFromUserId('7777777' + 'a'.repeat(45)), 0xffffffff);
  // 'baaaaaa' = 00001 then zeros: bit 34 - 3 = bit 27 of the 32.
  assert.equal(accountIdFromUserId('baaaaaa'), 1 << 27);
  assert.equal(accountIdFromUserId('BAAAAAA'), 1 << 27);
});

test('steam id 64 and back', () => {
  assert.equal(steamId64FromAccountId(1), '76561197960265729');
  assert.equal(steamId64FromAccountId(0xffffffff), '76561202255233023');
  assert.equal(accountIdFromSteamId64('76561197960265729'), 1);
  for (const id of [1, 123456789, 0xffffffff]) {
    assert.equal(accountIdFromSteamId64(steamId64FromAccountId(id)), id);
  }
});

test('a user id that is not Base32 throws', () => {
  assert.throws(() => accountIdFromUserId('1111111'));
});

test('choice: an own Steam identity keeps its id, a generated one is replaced', () => {
  const own = chooseStoreId({ steamId64: '76561198000000042', generated: false }, 'baaaaaa');
  assert.equal(own.accountId, accountIdFromSteamId64('76561198000000042'));
  assert.equal(own.steamId64, '76561198000000042');
  const made = chooseStoreId({ steamId64: '76561198000000042', generated: true }, 'baaaaaa');
  assert.equal(made.accountId, 1 << 27);
  assert.equal(made.steamId64, steamId64FromAccountId(1 << 27));
  assert.equal(chooseStoreId(null, 'baaaaaa').accountId, 1 << 27);
});

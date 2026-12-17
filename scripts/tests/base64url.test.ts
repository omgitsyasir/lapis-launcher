import assert from 'node:assert/strict';
import { test } from 'node:test';
import { decode, encode } from '../../src/lib/base64url.ts';

test('round-trips every byte value', () => {
  const every = Array.from({ length: 256 }, (_, byte) => byte);
  for (const bytes of [every, every.slice(1), every.slice(2), []]) assert.deepEqual(decode(encode(bytes)), bytes);
  assert.equal(encode(new Uint8Array(every)), encode(every));
});

test('matches RFC 4648 base64url vectors without padding', () => {
  const vectors: [string, string][] = [
    ['', ''], ['f', 'Zg'], ['fo', 'Zm8'], ['foo', 'Zm9v'], ['foob', 'Zm9vYg'], ['fooba', 'Zm9vYmE'], ['foobar', 'Zm9vYmFy'],
  ];
  for (const [plain, coded] of vectors) {
    const bytes = [...new TextEncoder().encode(plain)];
    assert.equal(encode(bytes), coded);
    assert.deepEqual(decode(coded), bytes);
  }
  assert.equal(encode([0xfb, 0xff, 0xbf]), '-_-_');
});

test('a bad string throws without echoing it', () => {
  for (const bad of ['SECRETKIT=', 'SECRET+KIT', 'SECRET/KIT', 'SECRET KIT', 'SECRE']) {
    assert.throws(
      () => decode(bad),
      (error: Error) => error instanceof Error && !error.message.includes('SECRE'),
      bad,
    );
  }
});

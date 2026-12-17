import assert from 'node:assert/strict';
import { test } from 'node:test';
import { AVATAR_MAX_BYTES, checkAvatar, sniffAvatar } from '../../src/lib/avatar-check.ts';
import { fitAvatar, type AvatarEncoder, type EncodeJob } from '../../src/lib/avatar-fit.ts';
import { avatarPng } from '../../src/lib/styles/avatar-art.ts';

const ascii = (text: string): number[] => [...text].map((char) => char.charCodeAt(0));
const le = (value: number, bytes: number): number[] => Array.from({ length: bytes }, (_, i) => (value >>> (8 * i)) & 255);

/** A WebP header of the named kind with the given size, padded to `length` bytes. */
function webp(kind: 'VP8 ' | 'VP8L' | 'VP8X', width: number, height: number, length = 64): Uint8Array {
  const head = [...ascii('RIFF'), 0, 0, 0, 0, ...ascii('WEBP'), ...ascii(kind), 0, 0, 0, 0];
  let body: number[];
  if (kind === 'VP8X') body = [0, 0, 0, 0, ...le(width - 1, 3), ...le(height - 1, 3)];
  else if (kind === 'VP8L') body = [0x2f, ...le(((height - 1) << 14) | (width - 1), 4)];
  else body = [0, 0, 0, 0x9d, 0x01, 0x2a, ...le(width, 2), ...le(height, 2)];
  const out = new Uint8Array(Math.max(length, head.length + body.length));
  out.set([...head, ...body]);
  return out;
}

/** A PNG header with the given size and byte length (not decodable, only checkable). */
function fakePng(side: number, length: number): Uint8Array {
  const small = avatarPng(1, 4);
  const out = new Uint8Array(Math.max(length, small.length));
  out.set(small.subarray(0, 33));
  new DataView(out.buffer).setUint32(16, side);
  new DataView(out.buffer).setUint32(20, side);
  return out;
}

test('avatarPng satisfies the engine checks', () => {
  const checked = checkAvatar(avatarPng(7));
  assert.deepEqual(checked, { ok: true, format: 'png', width: 64, height: 64 });
  assert.deepEqual(avatarPng(7), avatarPng(7));
  assert.notDeepEqual(avatarPng(7), avatarPng(8));
});

test('the three WebP headers are read without decoding', () => {
  for (const kind of ['VP8 ', 'VP8L', 'VP8X'] as const) {
    assert.deepEqual(sniffAvatar(webp(kind, 300, 200)), { format: 'webp', width: 300, height: 200 }, kind);
    assert.deepEqual(checkAvatar(webp(kind, 512, 512)), { ok: true, format: 'webp', width: 512, height: 512 }, kind);
  }
});

test('checkAvatar refuses a wrong magic, too many bytes, a side over 512 and a zero side', () => {
  assert.deepEqual(checkAvatar(new Uint8Array(64)), { ok: false, reason: 'format' });
  assert.deepEqual(checkAvatar(new TextEncoder().encode('GIF89a and some more text to be long enough')), { ok: false, reason: 'format' });
  assert.deepEqual(checkAvatar(fakePng(64, AVATAR_MAX_BYTES + 1)), { ok: false, reason: 'size' });
  assert.equal(checkAvatar(fakePng(64, AVATAR_MAX_BYTES)).ok, true);
  assert.deepEqual(checkAvatar(fakePng(513, 100)), { ok: false, reason: 'dimensions' });
  assert.deepEqual(checkAvatar(fakePng(0, 100)), { ok: false, reason: 'dimensions' });
  assert.deepEqual(checkAvatar(webp('VP8X', 513, 10)), { ok: false, reason: 'dimensions' });
});

const BIG = AVATAR_MAX_BYTES + 5_000;

function encoder(make: (job: EncodeJob) => { bytes: Uint8Array; format: 'png' | 'webp' } | null) {
  const jobs: EncodeJob[] = [];
  const encode: AvatarEncoder = async (job) => (jobs.push(job), make(job));
  return { encode, jobs };
}

test('fitAvatar: the first WebP that fits is taken, at the centre-cropped square', async () => {
  const { encode, jobs } = encoder((job) => ({ bytes: webp('VP8X', job.side, job.side, 2_000), format: 'webp' }));
  const fitted = await fitAvatar({ width: 2000, height: 1000 }, encode);
  assert.equal(fitted.format, 'webp');
  assert.equal(fitted.side, 512);
  assert.equal(jobs.length, 1);
  assert.deepEqual(jobs[0], { format: 'webp', side: 512, quality: 0.92 });
  assert.equal((await fitAvatar({ width: 300, height: 900 }, encode)).side, 300);
});

test('fitAvatar: quality steps down until the result fits', async () => {
  const { encode, jobs } = encoder((job) => ({
    bytes: webp('VP8X', job.side, job.side, job.quality > 0.7 ? BIG : 1_000),
    format: 'webp',
  }));
  const fitted = await fitAvatar({ width: 800, height: 800 }, encode);
  assert.deepEqual(jobs.map((job) => job.quality), [0.92, 0.82, 0.72, 0.62]);
  assert.equal(fitted.side, 512);
});

test('fitAvatar: a webview that answers PNG for WebP gets PNG, and the side steps down', async () => {
  const { encode, jobs } = encoder((job) => ({ bytes: fakePng(job.side, job.side > 256 ? BIG : 1_000), format: 'png' }));
  const fitted = await fitAvatar({ width: 4000, height: 4000 }, encode);
  assert.equal(fitted.format, 'png');
  assert.equal(fitted.side, 256);
  assert.deepEqual(jobs.map((job) => `${job.format}${job.side}`), ['webp512', 'png512', 'png384', 'png256']);
});

test('fitAvatar: an encoder that returns nothing is unreadable', async () => {
  const { encode } = encoder(() => null);
  await assert.rejects(fitAvatar({ width: 100, height: 100 }, encode), { code: 'avatar.unreadable' });
});

test('fitAvatar: when nothing fits it says too large', async () => {
  const webpOnly = encoder((job) => ({ bytes: webp('VP8X', job.side, job.side, BIG), format: 'webp' }));
  await assert.rejects(fitAvatar({ width: 900, height: 900 }, webpOnly.encode), { code: 'avatar.tooLarge' });
  // The full side tried every quality, then each smaller side once.
  assert.equal(webpOnly.jobs.length, 7 + 6);
  const pngOnly = encoder((job) => ({ bytes: fakePng(job.side, BIG), format: 'png' }));
  await assert.rejects(fitAvatar({ width: 900, height: 900 }, pngOnly.encode), { code: 'avatar.tooLarge' });
});

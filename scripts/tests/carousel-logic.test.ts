import assert from 'node:assert/strict';
import { test } from 'node:test';
import { mediaItems, nextPlayable, step, trailerSources } from '../../src/lib/carousel-logic.ts';
import { trailerFromWire, type Trailer } from '../../src/lib/media-types.ts';

const trailer = (name: string, extra: Partial<Trailer> = {}): Trailer => ({
  name, poster: null, webm: null, mp4: null, hls: null, ...extra,
});
const shot = (n: number) => ({ thumb: `t${n}`, full: `f${n}` });

test('trailers come before screenshots, with stable keys', () => {
  const items = mediaItems({ trailers: [trailer('a'), trailer('b')], screenshots: [shot(1), shot(2)] });
  assert.deepEqual(items.map((i) => i.key), ['trailer:0', 'trailer:1', 'shot:0', 'shot:1']);
});

test('step wraps both ways', () => {
  assert.equal(step(0, -1, 4), 3);
  assert.equal(step(3, 1, 4), 0);
  assert.equal(step(1, 1, 4), 2);
  assert.equal(step(0, 1, 0), 0);
});

test('nextPlayable skips unplayable trailers and wraps', () => {
  const items = mediaItems({ trailers: [trailer('a'), trailer('b')], screenshots: [shot(1)] });
  assert.equal(nextPlayable(items, 0, new Set(['trailer:0', 'trailer:1'])), 2);
  assert.equal(nextPlayable(items, 0, new Set(['trailer:1'])), 2);
  assert.equal(nextPlayable(items, 2, new Set(['trailer:0'])), 1);
  assert.equal(nextPlayable(items, 2, new Set(['trailer:0', 'trailer:1'])), 2);
});

test('nextPlayable returns from when every item is an unplayable trailer', () => {
  const items = mediaItems({ trailers: [trailer('a'), trailer('b')], screenshots: [] });
  assert.equal(nextPlayable(items, 0, new Set(['trailer:0', 'trailer:1'])), 0);
});

test('trailerSources orders webm, mp4, hls and drops hls offline or unsupported', () => {
  const t = trailer('a', { webm: 'a.webm', mp4: 'a.mp4', hls: 'https://x/a.m3u8' });
  const types = (online: boolean, canHls: boolean) =>
    trailerSources(t, { online, canHls }).map((s) => s.src);
  assert.deepEqual(types(true, true), ['a.webm', 'a.mp4', 'https://x/a.m3u8']);
  assert.deepEqual(types(false, true), ['a.webm', 'a.mp4']);
  assert.deepEqual(types(true, false), ['a.webm', 'a.mp4']);
  assert.deepEqual(trailerSources(trailer('b'), { online: true, canHls: true }), []);
});

test('trailerFromWire tells mp4 from webm', () => {
  const wire = { name: 'n', thumbnail: 'p.jpg', hlsUrl: 'https://x/h.m3u8' };
  assert.deepEqual(trailerFromWire({ ...wire, video: 'v.MP4' }), {
    name: 'n', poster: 'p.jpg', webm: null, mp4: 'v.MP4', hls: 'https://x/h.m3u8',
  });
  const webm = trailerFromWire({ ...wire, video: 'v.webm' });
  assert.equal(webm.webm, 'v.webm');
  assert.equal(webm.mp4, null);
  assert.equal(trailerFromWire({ ...wire, video: null }).webm, null);
});

import assert from 'node:assert/strict';
import { test } from 'node:test';
import { mapAssets, type GameDetails } from '../../src/lib/media-types.ts';
import type { ArtworkImage } from '../../src/lib/artwork-types.ts';
import type { GameEntity } from '../../src/lib/types.ts';
import {
  gameWithUrls, mediaUrl, probeOf, processorStatusOf, userMediaInputs,
} from '../../src/lib/wire-map.ts';

const toUrl = (path: string) => `asset://${path}`;
const img = (kind: ArtworkImage['kind'], localPath: string | null, remoteUrl: string | null = null): ArtworkImage =>
  ({ kind, localPath, remoteUrl, sortOrder: 0 });

const game = (extra: Partial<GameEntity> = {}): GameEntity =>
  ({ id: 'g', artwork: { images: [img('Poster', 'a/p.png')] }, ...extra }) as GameEntity;

test('mediaUrl leaves http(s) alone and converts the rest', () => {
  assert.equal(mediaUrl('https://x/a.png', toUrl), 'https://x/a.png');
  assert.equal(mediaUrl('HTTP://x/a.png', toUrl), 'HTTP://x/a.png');
  assert.equal(mediaUrl('C:/m/a.png', toUrl), 'asset://C:/m/a.png');
});

test('gameWithUrls reaches the logo, screenshots and trailer posters', () => {
  const media = () => ({
    logo: img('Logo', 'm/l.png'),
    screenshots: [
      { full: img('Screenshot', 'm/s.png'), thumb: img('Screenshot', 'm/t.png') },
      { full: img('Screenshot', null, 'https://x/s.png'), thumb: null },
    ],
    trailers: [{ name: 'T', poster: img('Video', 'm/v.png'), webm: null, mp4: null, hls: null }],
  });
  const out = gameWithUrls(
    game({
      artwork: { images: [img('Poster', 'a/p.png')], ...media() },
      effective: { icon: null, cover: img('Poster', 'a/p.png'), background: null, ...media() } as never,
    }),
    toUrl,
  );
  assert.equal(out.artwork.images[0]!.remoteUrl, 'asset://a/p.png');
  for (const m of [out.artwork, out.effective!]) {
    assert.equal(m.logo?.remoteUrl, 'asset://m/l.png');
    assert.equal(m.screenshots![0]!.full.remoteUrl, 'asset://m/s.png');
    assert.equal(m.screenshots![0]!.thumb?.remoteUrl, 'asset://m/t.png');
    assert.equal(m.screenshots![1]!.full.remoteUrl, 'https://x/s.png');
    assert.equal(m.screenshots![1]!.thumb, null);
    assert.equal(m.trailers![0]!.poster?.remoteUrl, 'asset://m/v.png');
  }
  assert.equal(out.effective!.cover?.remoteUrl, 'asset://a/p.png');
});

test('an http(s) image is never given to the asset converter', () => {
  const seen: string[] = [];
  const spy = (path: string) => (seen.push(path), `asset://${path}`);
  const remote = img('Poster', 'https://cdn/p.png');
  const out = gameWithUrls(
    game({ artwork: { images: [remote], logo: img('Logo', 'http://cdn/l.png') } }),
    spy,
  );
  assert.deepEqual(seen, []);
  assert.equal(out.artwork.images[0]!.remoteUrl, 'https://cdn/p.png');
  assert.equal(out.artwork.logo?.remoteUrl, 'http://cdn/l.png');
});

test('mapAssets passes remote screenshots, posters and streams through', () => {
  const details = {
    art: { cover: 'c.png', header: null, hero: null, logo: 'https://x/l.png', icon: null, logoPosition: null },
    screenshots: [{ thumb: 't.png', full: 'https://x/f.png' }],
    trailers: [{
      name: 'T', poster: 'https://x/p.png', webm: 'https://x/t.webm', mp4: 'local.mp4', hls: 'https://x/h.m3u8',
    }],
    dlc: [], achievements: [],
  } as unknown as GameDetails;
  const seen: string[] = [];
  const out = mapAssets(details, (path) => (seen.push(path), `/f/${path}`));
  assert.deepEqual(seen.sort(), ['c.png', 'local.mp4', 't.png']);
  assert.equal(out.art.logo, 'https://x/l.png');
  assert.equal(out.screenshots[0]!.full, 'https://x/f.png');
  assert.equal(out.screenshots[0]!.thumb, '/f/t.png');
  assert.deepEqual(
    [out.trailers[0]!.poster, out.trailers[0]!.webm, out.trailers[0]!.mp4, out.trailers[0]!.hls],
    ['https://x/p.png', 'https://x/t.webm', '/f/local.mp4', 'https://x/h.m3u8'],
  );
});

test('probeOf and processorStatusOf are null for a game without the fields', () => {
  assert.equal(probeOf(game()), null);
  assert.equal(processorStatusOf(game()), null);
  const probe = { exeCandidates: [], steamworks: null, antiCheat: [], launchers: [], willUseEmu: false, probedAt: null };
  const known = game({
    probe,
    processor: { enabled: true, toolId: 't', exe: null, status: 'pending', record: null },
  });
  assert.equal(probeOf(known), probe);
  assert.equal(processorStatusOf(known), 'pending');
});

test('userMediaInputs turns stored overrides into inputs', () => {
  assert.deepEqual(userMediaInputs({ screenshots: null, trailers: null }), { screenshots: null, trailers: null });
  assert.deepEqual(userMediaInputs({ screenshots: [], trailers: [] }), { screenshots: [], trailers: [] });
  const out = userMediaInputs({
    screenshots: [{ full: { kind: 'local', path: 'g/u/a.png' }, thumb: { kind: 'remote', url: 'https://x/t.png' } }],
    trailers: [{
      name: null, poster: { kind: 'local', path: 'g/u/p.png' }, webm: null, mp4: 'https://x/t.mp4', hls: null,
    }],
  });
  assert.deepEqual(out.screenshots, [
    { full: { kind: 'stored', path: 'g/u/a.png' }, thumb: { kind: 'url', url: 'https://x/t.png' } },
  ]);
  assert.deepEqual(out.trailers, [{
    name: null, poster: { kind: 'stored', path: 'g/u/p.png' }, webm: null, mp4: 'https://x/t.mp4', hls: null,
  }]);
});

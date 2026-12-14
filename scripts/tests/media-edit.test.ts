import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { ArtworkImage } from '../../src/lib/artwork-types.ts';
import {
  blankTrailer, canAdd, canAddShot, canAddTrailer, customize, listInputs, listProblems, listsFrom,
  moveItem, removeItem, shotProblem, trailerProblem, type ShotDraft,
} from '../../src/lib/media-edit.ts';
import { defaultUserDetails, MAX_SCREENSHOTS, MAX_TRAILERS } from '../../src/lib/user-types.ts';
import { userMediaInputs } from '../../src/lib/wire-map.ts';

const img = (localPath: string | null, remoteUrl: string | null): ArtworkImage =>
  ({ kind: 'Screenshot', localPath, remoteUrl, sortOrder: 0 });

const user = {
  ...defaultUserDetails(),
  screenshots: [
    { full: { kind: 'local' as const, path: 'g/s1.png' }, thumb: null },
    { full: { kind: 'remote' as const, url: 'https://x/s2.png' }, thumb: { kind: 'local' as const, path: 'g/t2.png' } },
  ],
  trailers: [{
    name: 'T', poster: { kind: 'remote' as const, url: 'https://x/p.png' },
    webm: 'https://x/t.webm', mp4: null, hls: null,
  }],
};

const effective = {
  screenshots: [
    { full: img('g/s1.png', 'asset://s1'), thumb: null },
    { full: img(null, 'https://x/s2.png'), thumb: img('g/t2.png', 'asset://t2') },
  ],
  trailers: [{
    name: 'T', poster: img(null, 'https://x/p.png'), webm: 'https://x/t.webm', mp4: null, hls: null,
  }],
};

test('listsFrom keeps stored inputs and takes previews by index', () => {
  const lists = listsFrom(user, effective);
  assert.deepEqual(lists.screenshots, [
    { full: { kind: 'stored', path: 'g/s1.png' }, thumb: null, preview: 'asset://s1' },
    { full: { kind: 'url', url: 'https://x/s2.png' }, thumb: { kind: 'stored', path: 'g/t2.png' }, preview: 'asset://t2' },
  ]);
  assert.deepEqual(lists.trailers, [{
    name: 'T', poster: { kind: 'url', url: 'https://x/p.png' }, posterPreview: 'https://x/p.png',
    webm: 'https://x/t.webm', mp4: '', hls: '',
  }]);
  assert.deepEqual(listsFrom(defaultUserDetails(), effective), { screenshots: null, trailers: null });
});

test('an untouched draft sends what userMediaInputs sent', () => {
  assert.deepEqual(listInputs(listsFrom(user, effective)), userMediaInputs(user));
});

test('customize starts from what shows now and counts dropped items', () => {
  const shown = {
    screenshots: [
      { full: img('/c/a.png', 'asset://a'), thumb: null },
      { full: img(null, 'https://x/b.png'), thumb: null },
      { full: img(null, 'asset://only'), thumb: null },
      { full: img(null, null), thumb: null },
    ],
    trailers: [{ name: null, poster: null, webm: null, mp4: 'https://x/t.mp4', hls: null }],
  };
  const out = customize(shown);
  assert.equal(out.screenshots.dropped, 2);
  assert.deepEqual(out.screenshots.list.map((s) => s.full), [
    { kind: 'file', source: '/c/a.png' }, { kind: 'url', url: 'https://x/b.png' },
  ]);
  assert.equal(out.trailers.list[0]?.mp4, 'https://x/t.mp4');
  assert.equal(out.trailers.list[0]?.name, '');
});

test('listInputs strips previews and blanks', () => {
  const out = listInputs({
    screenshots: [{ full: { kind: 'file', source: 's' }, thumb: null, preview: 'p' }],
    trailers: [{ ...blankTrailer(), name: '  ', mp4: ' https://x/t.mp4 ' }],
  });
  assert.deepEqual(out.screenshots, [{ full: { kind: 'file', source: 's' }, thumb: null }]);
  assert.deepEqual(out.trailers, [{ name: null, poster: null, webm: null, mp4: 'https://x/t.mp4', hls: null }]);
  assert.deepEqual(listInputs({ screenshots: null, trailers: null }), { screenshots: null, trailers: null });
});

test('moveItem is a no-op at the ends; removeItem drops one', () => {
  assert.deepEqual(moveItem([1, 2, 3], 0, 1), [2, 1, 3]);
  assert.deepEqual(moveItem([1, 2, 3], 2, -1), [1, 3, 2]);
  assert.deepEqual(moveItem([1, 2, 3], 0, -1), [1, 2, 3]);
  assert.deepEqual(moveItem([1, 2, 3], 2, 1), [1, 2, 3]);
  const list = [1, 2];
  assert.notEqual(moveItem(list, 0, -1), list);
  assert.deepEqual(removeItem([1, 2, 3], 1), [1, 3]);
});

test('trailerProblem and shotProblem', () => {
  assert.equal(trailerProblem(blankTrailer()), 'Add at least one stream (WebM, MP4 or HLS)');
  assert.equal(trailerProblem({ ...blankTrailer(), mp4: 'ftp://x/t.mp4' }), 'Use an http(s) address');
  assert.equal(trailerProblem({ ...blankTrailer(), mp4: 'https://x/t.mp4' }), null);
  assert.equal(
    trailerProblem({ ...blankTrailer(), hls: 'https://x/a.m3u8', poster: { kind: 'url', url: 'nope' } }),
    'Use an http(s) address',
  );
  const shot = (url: string): ShotDraft => ({ full: { kind: 'url', url }, thumb: null, preview: null });
  assert.equal(shotProblem(shot('javascript:1')), 'Use an http(s) address');
  assert.equal(shotProblem(shot('https://x/a.png')), null);
  assert.equal(shotProblem({ full: { kind: 'file', source: 'C:/a.png' }, thumb: null, preview: null }), null);
});

test('listProblems names the first bad item', () => {
  assert.equal(listProblems({ screenshots: null, trailers: null }), null);
  const found = listProblems({ screenshots: [], trailers: [blankTrailer()] });
  assert.deepEqual(found, { list: 'trailers', index: 0, message: 'Add at least one stream (WebM, MP4 or HLS)' });
});

test('caps are 64 screenshots and 16 trailers', () => {
  assert.equal(canAdd(null, 2), true);
  assert.equal(canAdd([1, 2], 2), false);
  const shots = Array.from({ length: MAX_SCREENSHOTS }, () => ({ full: { kind: 'keep' as const }, thumb: null, preview: null }));
  assert.equal(canAddShot(shots.slice(1)), true);
  assert.equal(canAddShot(shots), false);
  const trailers = Array.from({ length: MAX_TRAILERS }, blankTrailer);
  assert.equal(canAddTrailer(trailers.slice(1)), true);
  assert.equal(canAddTrailer(trailers), false);
});

test('customize caps provider lists at the maximums', () => {
  const many = {
    screenshots: Array.from({ length: MAX_SCREENSHOTS + 5 }, () => ({ full: img('g/s.png', null), thumb: null })),
    trailers: Array.from({ length: MAX_TRAILERS + 3 }, () => effective.trailers[0]!),
  };
  const out = customize(many);
  assert.equal(out.screenshots.list.length, MAX_SCREENSHOTS);
  assert.equal(out.screenshots.dropped, 5);
  assert.equal(out.trailers.list.length, MAX_TRAILERS);
  assert.equal(out.trailers.dropped, 3);
});

test('listProblems flags an invalid screenshot url', () => {
  const bad: ShotDraft = { full: { kind: 'url', url: 'ftp://x/a.png' }, thumb: null, preview: null };
  assert.deepEqual(listProblems({ screenshots: [bad], trailers: null }), {
    list: 'screenshots', index: 0, message: 'Use an http(s) address',
  });
});

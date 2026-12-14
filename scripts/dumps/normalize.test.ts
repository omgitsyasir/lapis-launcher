import assert from 'node:assert/strict';
import { resolve } from 'node:path';
import { test } from 'node:test';
import { mapAssets } from '../../src/lib/media-types.ts';
import { launchProfiles, saveRules } from './normalize-launch.ts';
import { normalize, type Dump } from './normalize.ts';
import { inside } from './read.ts';
import { plainText } from './values.ts';

const dump = (parts: Partial<Dump> = {}): Dump => ({
  appId: 7, common: null, config: null, depots: null, ufs: null, extended: null,
  store: null, achievements: null, dlc: null, videos: null, files: new Set(), ...parts,
});

const option = (executable: string, config?: object, description?: string) => ({
  executable, config, description,
});

test('launch options drop betas, other systems and repeats; DLC ones are marked', () => {
  const profiles = launchProfiles(
    {
      launch: {
        10: option('tool.exe', { ownsdlc: '5' }, 'Artbook'),
        0: option('x64\\Game.exe', { oslist: 'windows' }, 'Play'),
        1: option('Debug.exe', { betakey: 'qa' }, 'Debug'),
        2: option('Game.app', { oslist: 'macos' }),
        3: option('x64/game.exe', undefined, 'Again'),
        4: option('x86\\Game.exe', undefined, 'Play'),
      },
    },
    'Title',
  );
  assert.deepEqual(
    profiles.map((p) => [p.name, p.requiresDlc]),
    [['Play', false], ['Play (2)', false], ['Artbook', true]],
  );
  assert.equal(launchProfiles({ launch: { 0: option('a.exe') } }, 'Title')[0]?.name, 'Title');
});

test('save rules are readable and follow OS overrides', () => {
  const [rule] = saveRules({
    savefiles: {
      0: { root: 'WinMyDocuments', path: 'Saves/{64BitSteamID}', pattern: '*.sav', recursive: '1' },
    },
    rootoverrides: {
      0: {
        os: 'MacOS', root: 'WinMyDocuments', useinstead: 'MacAppSupport',
        pathtransforms: { 0: { find: 'Saves', replace: 'Studio' } },
      },
    },
  });
  assert.equal(rule?.location, 'Documents/Saves/<Steam ID>');
  assert.equal(rule?.recursive, true);
  assert.deepEqual(rule?.overrides, [
    { os: 'MacOS', location: 'Application Support/Studio/<Steam ID>' },
  ]);
  assert.deepEqual(saveRules({ quota: '1' }), []);
});

test('DLC accepts a bare object, "None" and null fields', () => {
  const one = normalize(dump({ dlc: { appId: '9', name: 'Music', shortDescription: null } }));
  assert.deepEqual(one.dlc, [
    { appId: 9, name: 'Music', description: null, releaseDate: null, header: null },
  ]);
  assert.deepEqual(normalize(dump({ dlc: 'None' })).dlc, []);
  assert.deepEqual(normalize(dump({ dlc: null })).dlc, []);
});

test('store HTML becomes plain text', () => {
  const html = '<video><source src=x></video><h2>A &amp; B</h2><ul><li>one &#x2014; &lt;b&gt;</li></ul>';
  assert.equal(plainText(html), 'A & B\n\n• one — <b>');
  assert.equal(plainText('<br>'), null);
});

test('a repeated store category gives one feature', () => {
  const categories = [
    { id: 2, description: 'Single-player' },
    { id: 22, description: 'Steam Achievements' },
    { id: 99, description: 'Single-player' },
  ];
  assert.deepEqual(normalize(dump({ store: { categories } })).features, [
    'Single-player',
    'Steam Achievements',
  ]);
});

test('string numbers, logo position and review score are coerced', () => {
  const common = {
    review_score: '8',
    review_percentage: '87',
    metacritic_score: '91',
    library_assets: {
      logo_position: { pinned_position: 'BottomLeft', width_pct: '50.5', height_pct: '250' },
    },
  };
  const details = normalize(dump({ common }));
  assert.deepEqual(details.review, { score: 8, percent: 87 });
  assert.equal(details.metacritic, 91);
  assert.deepEqual(details.art.logoPosition, { pinned: 'BottomLeft', widthPct: 50.5, heightPct: 100 });
  assert.equal(normalize(dump({ common: { review_score: '0' } })).review, null);
});

test('asset paths are kept only when the file is there', () => {
  const files = new Set([
    'assets/library/cover_600x900.jpg',
    'assets/screenshots/ss_10_full.jpg',
    'assets/screenshots/ss_2_full.jpg',
    'assets/screenshots/ss_2_thumb.jpg',
  ]);
  const achievements = [{ apiName: 'A', localIcon: 'assets/library/cover_600x900.jpg', localIconGray: 'no.jpg' }];
  const details = normalize(dump({ files, achievements }));
  assert.equal(details.art.cover, 'assets/library/cover_600x900.jpg');
  assert.equal(details.art.hero, null);
  assert.equal(details.achievements[0]?.iconGray, null);
  assert.deepEqual(details.screenshots.map((s) => s.thumb), [
    'assets/screenshots/ss_2_thumb.jpg',
    'assets/screenshots/ss_10_full.jpg',
  ]);
  assert.equal(mapAssets(details, (p) => `/x/${p}`).art.cover, '/x/assets/library/cover_600x900.jpg');
});

test('paths cannot leave their root', () => {
  const root = resolve('dumps');
  assert.equal(inside(root, 'a', 'b.jpg'), resolve(root, 'a', 'b.jpg'));
  for (const bad of ['..', '../x', 'a/../../x', resolve('elsewhere'), '.']) {
    assert.equal(inside(root, bad), null, bad);
  }
});

test('trailers use the poster / webm / mp4 / hls shape', () => {
  const files = new Set(['assets/v/a.webm', 'assets/v/b.mp4', 'assets/v/p.jpg']);
  const videos = [
    { name: 'A', localVideo: 'assets/v/a.webm', localThumbnail: 'assets/v/p.jpg', hls_h264: 'https://cdn/a.m3u8' },
    { name: 'B', localVideo: 'assets/v/b.mp4', hls_h264: 'http://insecure/b.m3u8' },
  ];
  assert.deepEqual(normalize(dump({ files, videos })).trailers, [
    { name: 'A', poster: 'assets/v/p.jpg', webm: 'assets/v/a.webm', mp4: null, hls: 'https://cdn/a.m3u8' },
    { name: 'B', poster: null, webm: null, mp4: 'assets/v/b.mp4', hls: null },
  ]);
});

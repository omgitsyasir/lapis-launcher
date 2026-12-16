import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  addChip, dateToLastPlayed, formatPlaytimeInput, lastPlayedToDate, moveLink, parsePlaytime,
} from '../../src/lib/edit-fields.ts';
import {
  buildUserDetailsInput, dirtyParts, draftFrom, resetField, tabForError,
} from '../../src/lib/edit-logic.ts';
import { blankTrailer } from '../../src/lib/media-edit.ts';
import { formatDate } from '../../src/lib/format.ts';
import { effectiveOf } from '../../src/lib/effective.ts';
import {
  checkTitle, checkUserDetails, normalizeDetails, problemText,
} from '../../src/lib/user-details-check.ts';
import { defaultUserDetails, type UserDetailsInput } from '../../src/lib/user-types.ts';
import type { GameEntity } from '../../src/lib/types.ts';

const game = (extra: Partial<GameEntity> = {}): GameEntity =>
  ({
    id: 'g1', canonicalId: 'steam:1', title: 'Ember', state: 'Installed', stateDetail: null,
    installDir: null, installOrigin: 'Adopted', installSizeBytes: null,
    metadata: {
      description: 'Provider text', shortDescription: null, developers: ['Dev'], genres: ['Action'],
      publishers: ['Pub'], tags: ['Tag'], releasedOn: '2020-05-04T00:00:00Z', sortTitle: ' ',
    },
    overlay: { layers: [] },
    artwork: {
      images: [
        { kind: 'Poster', localPath: null, remoteUrl: '/b.png', sortOrder: 2 },
        { kind: 'Poster', localPath: null, remoteUrl: '/a.png', sortOrder: 1 },
        { kind: 'Hero', localPath: null, remoteUrl: '/hero.png', sortOrder: 0 },
      ],
    },
    actions: [{ name: 'Play', isPrimary: true, executable: 'a.exe' }],
    savePaths: [],
    playtime: {
      devices: {
        a: { seconds: 3600, sessions: 2, firstPlayed: null, lastPlayed: '2024-01-01T00:00:00Z' },
        b: { seconds: 600, sessions: 1, firstPlayed: null, lastPlayed: '2025-02-02T00:00:00Z' },
      },
    },
    capabilities: { canPlay: true, canUninstall: true },
    ...extra,
  }) as GameEntity;

const input = (over: Partial<UserDetailsInput> = {}): UserDetailsInput => ({
  ...defaultUserDetails(), ...over,
}) as UserDetailsInput;

test('effectiveOf falls back to provider and ledger values', () => {
  const eff = effectiveOf(game());
  assert.equal(eff.sortTitle, 'Ember');
  assert.equal(eff.releasedOn, '2020-05-04');
  assert.deepEqual(eff.developers, ['Dev']);
  assert.deepEqual(eff.tags, ['Tag']);
  assert.equal(eff.description, 'Provider text');
  assert.equal(eff.playtimeSeconds, 4200);
  assert.equal(eff.playCount, 3);
  assert.equal(eff.lastPlayed, '2025-02-02T00:00:00Z');
  assert.equal(eff.cover?.remoteUrl, '/a.png');
  assert.equal(eff.background?.remoteUrl, '/hero.png');
  assert.equal(eff.icon, null);
});

test('effectiveOf prefers overrides', () => {
  const user = {
    ...defaultUserDetails(), sortTitle: 'Zed', tags: ['Mine'], playtimeSecondsOverride: 5,
    playCountOverride: 9, lastPlayedOverride: '2026-01-01T00:00:00.000Z', hidden: true,
    cover: { kind: 'remote' as const, url: 'https://x/c.png' },
    icon: { kind: 'local' as const, path: 'media/i.png' },
  };
  const eff = effectiveOf(game({ user }));
  assert.equal(eff.sortTitle, 'Zed');
  assert.deepEqual(eff.tags, ['Mine']);
  assert.equal(eff.playtimeSeconds, 5);
  assert.equal(eff.playCount, 9);
  assert.equal(eff.lastPlayed, '2026-01-01T00:00:00.000Z');
  assert.equal(eff.hidden, true);
  assert.equal(eff.cover?.remoteUrl, 'https://x/c.png');
  assert.equal(eff.icon?.localPath, 'media/i.png');
});

test('draft round trip and dirtyParts', () => {
  const user = { ...defaultUserDetails(), tags: ['a'], links: [{ label: 'L', url: 'https://x' }] };
  const g = game({ user });
  const original = draftFrom(g);
  const built = buildUserDetailsInput(original);
  const { logo: _l, screenshots: _s, trailers: _t, ...plain } = user;
  assert.deepEqual(built, {
    ...plain, icon: { kind: 'keep' }, cover: { kind: 'keep' }, background: { kind: 'keep' },
    logo: { kind: 'keep' }, screenshots: null, trailers: null,
  });
  assert.deepEqual(dirtyParts(structuredClone(original), original), []);
  const change = (fn: (d: typeof original) => void) => {
    const d = structuredClone(original);
    fn(d);
    return dirtyParts(d, original);
  };
  assert.deepEqual(change((d) => (d.title = 'New')), ['title']);
  assert.deepEqual(change((d) => (d.details.favorite = true)), ['details']);
  assert.deepEqual(change((d) => (d.media.cover = { kind: 'clear' })), ['details']);
  assert.deepEqual(change((d) => (d.media.logo = { kind: 'clear' })), ['details']);
  assert.deepEqual(change((d) => (d.lists.trailers = [blankTrailer()])), ['details']);
  assert.deepEqual(change((d) => (d.lists.screenshots = [])), ['details']);
  assert.deepEqual(change((d) => d.actions.push({ name: 'x', isPrimary: false })), ['actions']);
  assert.deepEqual(change((d) => d.savePaths.push({ path: 'p' } as never)), ['saveRules']);
  assert.deepEqual(change((d) => (d.scripts.preLaunch.mode = 'inline')), ['scripts']);
  assert.deepEqual(change((d) => (d.scripts.postExit.runGlobal = false)), ['scripts']);
  const media = structuredClone(original);
  media.media.icon = { kind: 'file', source: 's', preview: 'p' };
  media.media.cover = { kind: 'url', url: 'https://u' };
  media.media.background = { kind: 'clear' };
  media.media.logo = { kind: 'file', source: 'l', preview: 'lp' };
  const out = buildUserDetailsInput(media);
  assert.deepEqual([out.icon, out.cover, out.background, out.logo],
    [{ kind: 'file', source: 's' }, { kind: 'url', url: 'https://u' }, null, { kind: 'file', source: 'l' }]);
  media.media.logo = { kind: 'url', url: 'https://l' };
  assert.deepEqual(buildUserDetailsInput(media).logo, { kind: 'url', url: 'https://l' });
  media.media.logo = { kind: 'clear' };
  assert.equal(buildUserDetailsInput(media).logo, null);
});

test('saving the dialog keeps the logo, screenshot and trailer overrides', () => {
  const user = {
    ...defaultUserDetails(),
    logo: { kind: 'local' as const, path: 'g/user/logo.png' },
    screenshots: [
      { full: { kind: 'local' as const, path: 'g/user/s1.png' }, thumb: null },
      {
        full: { kind: 'remote' as const, url: 'https://x/s2.png' },
        thumb: { kind: 'local' as const, path: 'g/user/t2.png' },
      },
    ],
    trailers: [{
      name: 'T', poster: { kind: 'remote' as const, url: 'https://x/p.png' },
      webm: 'https://x/t.webm', mp4: null, hls: null,
    }],
  };
  const out = buildUserDetailsInput(draftFrom(game({ user })));
  assert.deepEqual(out.logo, { kind: 'keep' });
  assert.deepEqual(out.screenshots, [
    { full: { kind: 'stored', path: 'g/user/s1.png' }, thumb: null },
    { full: { kind: 'url', url: 'https://x/s2.png' }, thumb: { kind: 'stored', path: 'g/user/t2.png' } },
  ]);
  assert.deepEqual(out.trailers, [{
    name: 'T', poster: { kind: 'url', url: 'https://x/p.png' },
    webm: 'https://x/t.webm', mp4: null, hls: null,
  }]);
  assert.equal(checkUserDetails(out), null);
  assert.equal(tabForError('screenshots[1].full can\'t be used: x'), 'media');
  assert.equal(tabForError('logo can\'t be used: x'), 'media');
});

test('edited lists are sent as override inputs and reset to null', () => {
  const draft = draftFrom(game({ user: defaultUserDetails() }));
  assert.deepEqual(draft.lists, { screenshots: null, trailers: null });
  draft.lists.screenshots = [{ full: { kind: 'file', source: 'C:/a.png' }, thumb: null, preview: 'p' }];
  draft.lists.trailers = [{ ...blankTrailer(), name: 'T', mp4: 'https://x/t.mp4' }];
  const out = buildUserDetailsInput(draft);
  assert.deepEqual(out.screenshots, [{ full: { kind: 'file', source: 'C:/a.png' }, thumb: null }]);
  assert.deepEqual(out.trailers, [{ name: 'T', poster: null, webm: null, mp4: 'https://x/t.mp4', hls: null }]);
  assert.equal(checkUserDetails(out), null);
  draft.lists.screenshots = null;
  assert.equal(buildUserDetailsInput(draft).screenshots, null);
});

test('resetField', () => {
  const draft = draftFrom(game({ user: { ...defaultUserDetails(), tags: ['a'] } }));
  assert.equal(resetField(draft, 'tags').details.tags, null);
  assert.deepEqual(draft.details.tags, ['a']);
});

test('moveLink', () => {
  const links = ['a', 'b', 'c'].map((label) => ({ label, url: 'https://x' }));
  assert.deepEqual(moveLink(links, 0, 1).map((l) => l.label), ['b', 'a', 'c']);
  assert.deepEqual(moveLink(links, 2, -1).map((l) => l.label), ['a', 'c', 'b']);
  assert.deepEqual(moveLink(links, 0, -1).map((l) => l.label), ['a', 'b', 'c']);
  assert.deepEqual(moveLink(links, 2, 1).map((l) => l.label), ['a', 'b', 'c']);
});

test('playtime and date helpers', () => {
  assert.equal(parsePlaytime('2h 24m'), 8640);
  assert.equal(parsePlaytime('2h'), 7200);
  assert.equal(parsePlaytime('45m'), 2700);
  assert.equal(parsePlaytime('90'), 5400);
  assert.equal(parsePlaytime('abc'), null);
  assert.equal(parsePlaytime('-5'), null);
  assert.equal(parsePlaytime(''), null);
  assert.equal(formatPlaytimeInput(8640), '2h 24m');
  assert.equal(new Date(dateToLastPlayed('2024-03-05')).getDate(), 5);
  assert.equal(lastPlayedToDate(dateToLastPlayed('2026-12-01')), '2026-12-01');
  assert.equal(formatDate(dateToLastPlayed('2026-12-01')), '1 Dec 2026');
  assert.equal(lastPlayedToDate(dateToLastPlayed('2024-03-05')), '2024-03-05');
  assert.equal(lastPlayedToDate(dateToLastPlayed('0002-12-01')), '0002-12-01');
  assert.equal(lastPlayedToDate(dateToLastPlayed('0099-01-01')), '0099-01-01');
  assert.doesNotThrow(() => dateToLastPlayed('275760-09-13'));
  assert.equal(lastPlayedToDate(dateToLastPlayed('275760-09-13')), '275760-09-13');
  assert.deepEqual(addChip(['A'], ' a '), ['A']);
  assert.deepEqual(addChip(['A'], ' b '), ['A', 'b']);
  assert.deepEqual(addChip(['A'], '  '), ['A']);
});

test('checkUserDetails uses the engine field names', () => {
  const links = (n: number, over = {}) =>
    Array.from({ length: n }, () => ({ label: 'L', url: 'https://x', ...over }));
  const now = new Date('2026-06-01T00:00:00Z');
  const bad = (over: Partial<UserDetailsInput>) => checkUserDetails(input(over), now);
  assert.equal(bad({}), null);
  assert.equal(problemText(bad({ links: links(1, { url: 'ftp://x' }) })!),
    "links[0].url can't be used: its scheme isn't allowed");
  assert.equal(bad({ links: links(65) })?.field, 'links');
  assert.equal(bad({ links: links(64) }), null);
  assert.deepEqual(bad({ links: links(1, { label: '' }) }), { field: 'links[0].label', reason: 'it is empty' });
  assert.equal(bad({ links: links(1, { label: 'x'.repeat(121) }) })?.field, 'links[0].label');
  assert.equal(bad({ cover: { kind: 'url', url: 'ftp://x' } })?.field, 'cover');
  assert.equal(bad({ cover: { kind: 'url', url: 'https://x' } }), null);
  assert.equal(bad({ releasedOn: '1899-12-31' })?.field, 'releasedOn');
  assert.equal(bad({ lastPlayedOverride: '2026-06-03T00:00:00.000Z' })?.field, 'lastPlayedOverride');
  assert.equal(bad({ lastPlayedOverride: '2026-06-01T00:00:00.000Z' }), null);
  assert.equal(bad({ playCountOverride: 1_000_001 })?.field, 'playCountOverride');
  assert.equal(checkTitle('   ')?.reason, 'it is empty');
  assert.equal(checkTitle(' ok '), null);
});

test('normalizeDetails trims and de-duplicates', () => {
  const out = normalizeDetails({
    ...defaultUserDetails(), sortTitle: '  ', description: ' hi ', tags: [' A ', 'a', '', 'B'],
    links: [{ label: ' L ', url: ' https://x ' }],
  });
  assert.equal(out.sortTitle, null);
  assert.equal(out.description, 'hi');
  assert.deepEqual(out.tags, ['A', 'B']);
  assert.deepEqual(out.links, [{ label: 'L', url: 'https://x' }]);
  assert.equal(out.developers, null);
});

test('tabForError', () => {
  assert.equal(tabForError("links[2].url can't be used: x"), 'links');
  assert.equal(tabForError("cover can't be used: x"), 'media');
  assert.equal(tabForError("background can't be used: x"), 'media');
  assert.equal(tabForError("playtimeSecondsOverride can't be used: x"), 'advanced');
  assert.equal(tabForError("lastPlayedOverride can't be used: x"), 'advanced');
  assert.equal(tabForError("tags[0] can't be used: x"), 'general');
  assert.equal(tabForError("title can't be used: x"), 'general');
});

test('config paths: the draft starts from the game; a path or snapshot change dirties it', () => {
  const rules = [{ path: '{InstallDir}/a.ini', snapshot: false }];
  const original = draftFrom(game({ configPaths: rules }));
  assert.deepEqual(original.configPaths, rules);
  assert.deepEqual(draftFrom(game()).configPaths, []);
  assert.deepEqual(dirtyParts(structuredClone(original), original), []);
  const edited = structuredClone(original);
  edited.configPaths[0].snapshot = true;
  assert.deepEqual(dirtyParts(edited, original), ['configPaths']);
  edited.configPaths[0].snapshot = false;
  edited.configPaths[0].path = '{InstallDir}/b.ini';
  assert.deepEqual(dirtyParts(edited, original), ['configPaths']);
});

test('achievement sources: the draft starts from the game and dirties only when they change', () => {
  const rules = [{ path: '{InstallDir}/a.ini', format: 'codex' }];
  const original = draftFrom(game({ achievementSources: rules }));
  assert.deepEqual(original.achievementSources, rules);
  assert.deepEqual(draftFrom(game()).achievementSources, []);
  assert.deepEqual(dirtyParts(structuredClone(original), original), []);
  const edited = structuredClone(original);
  edited.achievementSources[0].format = 'gse';
  assert.deepEqual(dirtyParts(edited, original), ['achievementSources']);
  edited.achievementSources = [];
  assert.deepEqual(dirtyParts(edited, original), ['achievementSources']);
});

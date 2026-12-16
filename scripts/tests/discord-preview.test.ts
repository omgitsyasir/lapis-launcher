import assert from 'node:assert/strict';
import { test } from 'node:test';
import { defaultDiscord } from '../../src/lib/discord-defaults.ts';
import { formatClock, formatMinutes, playedText, previewModel, renderTemplate } from '../../src/lib/discord-preview.ts';
import type { DiscordSample, DiscordSettings } from '../../src/lib/discord-types.ts';

const sample = (extra: Partial<DiscordSample> = {}): DiscordSample => ({
  title: 'Hades', tags: ['Roguelike'], collections: ['Favourites'],
  coverUrl: 'https://img/cover.png', heroUrl: 'https://img/hero.png', iconUrl: null, logoUrl: 'https://img/logo.png',
  storeUrl: 'https://store/hades', websiteUrl: null, pcgwUrl: 'https://pcgw/hades',
  platform: 'Windows', device: 'Desktop', playtimeMinutes: 135, sessionSeconds: 754,
  achievements: { unlocked: 3, total: 20 }, status: 'In the Underworld', steamFields: { score: '12' },
  party: { size: 2, max: 4 }, ...extra,
});
const withStatus = { line2: { preset: 'status' as const, template: '' } };
const settings = (extra: Partial<DiscordSettings> = {}): DiscordSettings => ({ ...defaultDiscord(), ...extra });

test('defaults show the title, the status, a session timer and the store button', () => {
  const m = previewModel(settings(), sample());
  assert.equal(m.hidden, null);
  assert.equal(m.headline, 'Playing Hades');
  assert.equal(m.memberLine, 'Playing Hades');
  assert.equal(m.line1, 'In the Underworld');
  assert.equal(m.line2, null);
  assert.equal(m.timer, '12:34 elapsed');
  assert.deepEqual(m.buttons, [{ label: 'Store page', url: 'https://store/hades' }]);
  assert.equal(m.party, 'Party 2 of 4');
  assert.equal(m.largeImage.url, 'https://img/cover.png');
  assert.equal(m.smallImage?.kind, 'lapis');
});

test('privacy levels', () => {
  const some = sample();
  const game = previewModel(settings({ privacy: 'gameOnly' }), some);
  assert.equal(game.headline, 'Playing Hades');
  assert.equal(game.line1, null);
  assert.equal(game.line2, null);
  assert.deepEqual(game.buttons, []);
  assert.equal(game.party, null);
  assert.equal(game.timer, '12:34 elapsed');
  assert.equal(game.largeImage.url, 'https://img/cover.png');
  assert.equal(game.smallImage?.kind, 'platform');
  assert.equal(game.smallImage?.text, 'Windows');
  const generic = previewModel(settings({ privacy: 'generic', applicationId: '123' }), some);
  assert.equal(generic.headline, 'Playing a game');
  assert.equal(generic.memberLine, 'Playing a game');
  assert.equal(generic.timer, '12:34 elapsed');
  assert.equal(generic.largeImage.kind, 'lapis');
  assert.equal(generic.largeImage.text, 'Lapis');
  assert.equal(generic.smallImage, null);
  assert.equal(generic.line1, null);
  assert.deepEqual(generic.buttons, []);
  const off = previewModel(settings({ privacy: 'off' }), some);
  assert.ok(off.hidden);
  assert.ok(previewModel(settings({ enabled: false }), some).hidden);
});

test('rules: tag and collection match, case-insensitive, the first match wins', () => {
  const rules = (list: DiscordSettings['rules']) => settings({ rules: list });
  assert.ok(previewModel(rules([{ kind: 'tag', value: 'roguelike', privacy: 'off' }]), sample()).hidden);
  assert.ok(previewModel(rules([{ kind: 'collection', value: 'FAVOURITES', privacy: 'off' }]), sample()).hidden);
  assert.equal(previewModel(rules([{ kind: 'tag', value: 'Racing', privacy: 'off' }]), sample()).hidden, null);
  // A tag rule does not look at collections, and the other way round.
  assert.equal(previewModel(rules([{ kind: 'collection', value: 'Roguelike', privacy: 'off' }]), sample()).hidden, null);
  const first = rules([
    { kind: 'tag', value: 'Roguelike', privacy: 'generic' },
    { kind: 'collection', value: 'Favourites', privacy: 'off' },
  ]);
  assert.equal(previewModel(first, sample()).headline, 'Playing a game');
  const loosened = settings({ privacy: 'off', rules: [{ kind: 'tag', value: 'Roguelike', privacy: 'full' }] });
  assert.equal(previewModel(loosened, sample()).hidden, null);
});

test('hideAdult hides nsfw and adult tags, even over a rule', () => {
  const adult = sample({ tags: ['Action', 'NSFW'] });
  assert.ok(previewModel(settings({ hideAdult: true }), adult).hidden);
  assert.ok(previewModel(settings({ hideAdult: true }), sample({ tags: ['adult'] })).hidden);
  assert.equal(previewModel(settings({ hideAdult: false }), adult).hidden, null);
  const ruled = settings({ hideAdult: true, rules: [{ kind: 'tag', value: 'NSFW', privacy: 'full' }] });
  assert.ok(previewModel(ruled, adult).hidden);
});

test('template tokens', () => {
  const line = { preset: 'custom' as const, template: '{title} | {platform} {device} | {playtime} | {session} | {achievements} | {field:score}' };
  const m = previewModel(settings({ line1: line, steamFields: 'keys', steamKeys: ['score'] }), sample());
  assert.equal(m.line1, 'Hades | Windows Desktop | 2h 15m | 12:34 | 3/20 | 12');
  assert.equal(previewModel(settings({ line2: { preset: 'playtime', template: '' } }), sample()).line2, '2h 15m played');
  assert.equal(previewModel(settings({ line2: { preset: 'none', template: '' } }), sample()).line2, null);
});

test('Steam field filter', () => {
  const field = { preset: 'custom' as const, template: '{field:score}' };
  assert.equal(previewModel(settings({ line1: field }), sample()).line1, 'In game');
  assert.equal(previewModel(settings({ line1: field, steamFields: 'keys', steamKeys: ['score'] }), sample()).line1, '12');
  // No filter on status when none is allowed.
  assert.equal(previewModel(settings({ ...withStatus, steamFields: 'none' }), sample()).line2, 'In game');
  // Chosen keys that leave status out hide it.
  assert.equal(previewModel(settings({ ...withStatus, steamFields: 'keys', steamKeys: ['score'] }), sample()).line2, 'In game');
});

test('unresolved policy: hide, fallback, raw', () => {
  const token = sample({ status: '#Menu_Main' });
  assert.equal(previewModel(settings({ ...withStatus, unresolved: 'hide' }), token).line2, null);
  assert.equal(previewModel(settings({ ...withStatus, unresolved: 'fallback', fallbackText: 'Out there' }), token).line2, 'Out there');
  assert.equal(previewModel(settings({ ...withStatus, unresolved: 'raw' }), token).line2, '#Menu_Main');
  const none = sample({ status: null });
  assert.equal(previewModel(settings({ ...withStatus, unresolved: 'raw' }), none).line2, '{status}');
  assert.equal(previewModel(settings({ ...withStatus, unresolved: 'hide' }), none).line2, null);
  // A partly unresolved custom line follows the same policy as a whole.
  const mixed = { preset: 'custom' as const, template: '{title} - {status}' };
  assert.equal(previewModel(settings({ line1: mixed, unresolved: 'hide' }), none).line1, null);
  assert.equal(previewModel(settings({ line1: mixed }), none).line1, 'In game');
  assert.equal(previewModel(settings({ line1: mixed, unresolved: 'raw' }), none).line1, 'Hades - {status}');
});

test('raw policy never prints a template for a field the setting filters out', () => {
  const raw = settings({ ...withStatus, unresolved: 'raw', steamFields: 'none' });
  assert.equal(previewModel(raw, sample()).line2, null);
  const field = { preset: 'custom' as const, template: '{field:score}' };
  assert.equal(previewModel({ ...raw, line1: field }, sample()).line1, null);
  const keyed = settings({ unresolved: 'raw', steamFields: 'keys', steamKeys: ['score'], line1: field });
  assert.equal(previewModel(keyed, sample({ steamFields: { score: '#Score_Raw' } })).line1, '#Score_Raw');
});

test('member-list source', () => {
  const both = { line1: { preset: 'custom' as const, template: '{platform}' }, line2: { preset: 'status' as const, template: '' } };
  assert.equal(previewModel(settings({ ...both, memberList: 'line2' }), sample()).memberLine, 'Playing In the Underworld');
  assert.equal(previewModel(settings({ ...both, memberList: 'line1' }), sample()).memberLine, 'Playing Windows');
  const hidden = sample({ status: null });
  assert.equal(previewModel(settings({ ...both, memberList: 'line2', unresolved: 'hide' }), hidden).memberLine, 'Playing Hades');
});

test('empty variables leave no separator; unknown ones are shown as written', () => {
  const s = settings();
  const bare = sample({ platform: '', device: '', achievements: { unlocked: 0, total: 0 } });
  assert.equal(renderTemplate('{title} \u00b7 {platform}', s, bare), 'Hades');
  assert.equal(renderTemplate('{platform} \u00b7 {title}', s, bare), 'Hades');
  assert.equal(renderTemplate('{title} - {platform} - {device}', s, bare), 'Hades');
  assert.equal(renderTemplate('{title} | {platform} | {playtime}', s, bare), 'Hades | 2h 15m');
  assert.equal(renderTemplate('{title} \u00b7 {platform}', s, sample()), 'Hades \u00b7 Windows');
  assert.equal(renderTemplate('{achievements}', s, bare), null);
  assert.equal(renderTemplate('Half-Life {platform}', s, bare), 'Half-Life');
  assert.equal(renderTemplate('{title} {nope}', s, sample()), 'Hades {nope}');
});

test('a line that repeats the game name is left out', () => {
  const same = { preset: 'title' as const, template: '' };
  const m = previewModel(settings({ line1: same, line2: { preset: 'status', template: '' } }), sample());
  assert.equal(m.line1, null);
  assert.equal(m.line2, 'In the Underworld');
  assert.equal(previewModel(settings({ name: 'lapis', line1: same }), sample()).line1, 'Hades');
});

test('timer', () => {
  assert.equal(previewModel(settings({ timer: 'none' }), sample()).timer, null);
  const total = previewModel(settings({ timer: 'total' }), sample());
  assert.equal(total.timer, null);
  assert.equal(total.line2, '2 h played');
  const with2 = settings({ timer: 'total', line2: { preset: 'status', template: '' } });
  assert.equal(previewModel(with2, sample()).line2, 'In the Underworld \u00b7 2 h played');
  // Full only: no clock and no text at the other levels.
  const gameOnly = previewModel(settings({ timer: 'total', privacy: 'gameOnly' }), sample());
  assert.deepEqual([gameOnly.timer, gameOnly.line2], [null, null]);
  assert.equal(playedText(30), '30 min');
  assert.equal(playedText(2040), '34 h');
  assert.equal(formatClock(3725), '1:02:05');
  assert.equal(formatMinutes(45), '45m');
});

test('images fall back to the Lapis logo', () => {
  assert.equal(previewModel(settings({ largeImage: 'hero' }), sample()).largeImage.url, 'https://img/hero.png');
  const noIcon = previewModel(settings({ largeImage: 'icon' }), sample());
  assert.equal(noIcon.largeImage.kind, 'lapis');
  assert.equal(noIcon.largeImage.url, null);
  assert.equal(previewModel(settings({ smallImage: 'none' }), sample()).smallImage, null);
  assert.equal(previewModel(settings({ smallImage: 'platform', smallImageText: '' }), sample()).smallImage?.text, 'Windows');
  assert.equal(previewModel(settings({ smallImage: 'platform' }), sample()).smallImage?.text, 'Lapis');
  assert.equal(previewModel(settings({ smallImageText: 'Playing on {device}' }), sample()).smallImage?.text, 'Playing on Desktop');
});

test('buttons: skipped without a link, at most two', () => {
  const both = settings({ buttons: [{ kind: 'website' }, { kind: 'pcgamingwiki' }] });
  assert.deepEqual(previewModel(both, sample()).buttons.map((b) => b.label), ['PCGamingWiki']);
  const custom = settings({
    buttons: [{ kind: 'store' }, { kind: 'custom', label: 'Join', url: 'https://join.example' }],
  });
  assert.deepEqual(previewModel(custom, sample()).buttons.map((b) => b.label), ['Store page', 'Join']);
  const bad = settings({ buttons: [{ kind: 'custom', label: 'Hi', url: 'javascript:1' }, { kind: 'custom', label: '', url: 'https://a.b' }] });
  assert.deepEqual(previewModel(bad, sample()).buttons, []);
  const three = { ...custom, buttons: [{ kind: 'store' }, { kind: 'pcgamingwiki' }, { kind: 'store' }] } as unknown as DiscordSettings;
  assert.equal(previewModel(three, sample()).buttons.length, 2);
});

test('name: the game or Lapis; party off', () => {
  const lapis = previewModel(settings({ name: 'lapis' }), sample());
  assert.equal(lapis.headline, 'Playing Lapis');
  assert.equal(previewModel(settings({ party: false }), sample()).party, null);
  assert.equal(previewModel(settings(), sample({ party: null })).party, null);
});

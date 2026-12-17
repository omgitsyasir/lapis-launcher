import assert from 'node:assert/strict';
import { test } from 'node:test';
import { DEFAULT_DISCORD, defaultDiscord } from '../../src/lib/discord-defaults.ts';
import {
  effectiveDiscord, isOverridden, overrideCount, resetAll, resetOverride, setOverride,
} from '../../src/lib/discord-overrides.ts';
import { GROUPS, GROUP_TITLES, OPTIONS, describeValue, optionsOf } from '../../src/lib/discord-options.ts';
import { parseDiscordOverrides, parseDiscordSettings } from '../../src/lib/discord-parse.ts';

test('defaults match the roadmap brackets', () => {
  const d = defaultDiscord();
  assert.equal(d.enabled, true);
  assert.equal(d.privacy, 'full');
  assert.deepEqual(d.rules, []);
  assert.equal(d.hideAdult, false);
  assert.equal(d.hideUnfocused, false);
  assert.equal(d.idleHideMinutes, null);
  assert.equal(d.memberList, 'name');
  assert.equal(d.line1.preset, 'status');
  assert.equal(d.line2.preset, 'none');
  assert.equal(d.steamFields, 'status');
  assert.equal(d.unresolved, 'fallback');
  assert.equal(d.fallbackText, 'In game');
  assert.equal(d.achievementFlashSeconds, null);
  assert.equal(d.party, true);
  assert.equal(d.timer, 'session');
  assert.equal(d.largeImage, 'cover');
  assert.equal(d.smallImage, 'lapis');
  assert.equal(d.clickable, 'off');
  assert.deepEqual(d.buttons, [{ kind: 'store' }, { kind: 'none' }]);
  assert.equal(d.name, 'game');
  assert.equal(d.browsing, false);
});

test('every option has a label, a hint and a place on screen', () => {
  for (const key of Object.keys(DEFAULT_DISCORD)) {
    const info = OPTIONS[key as keyof typeof OPTIONS];
    assert.ok(info?.label && info.hint, key);
    assert.ok(describeValue(key as keyof typeof OPTIONS, DEFAULT_DISCORD).length > 0, key);
  }
  assert.ok(optionsOf('outside', 'defaults').includes('browsing'));
  assert.ok(!optionsOf('outside', 'game').includes('browsing'));
  assert.ok(optionsOf('advanced', 'game').includes('applicationId'));
  assert.ok(!optionsOf('advanced', 'defaults').includes('applicationId'));
});

test('sections are in screen order and every option is in one', () => {
  assert.deepEqual(GROUPS.map((g) => GROUP_TITLES[g]), [
    'Visibility', 'Hide automatically', 'Rules', 'Card', 'Status text', 'Images & timer', 'Name', 'Advanced', 'Outside games',
  ]);
  assert.deepEqual(optionsOf('hide', 'defaults'), ['hideAdult', 'hideUnfocused', 'idleHideMinutes']);
  assert.deepEqual(optionsOf('hide', 'game'), ['hideUnfocused', 'idleHideMinutes']);
  assert.deepEqual(optionsOf('card', 'game'), ['line1', 'line2', 'buttons']);
  assert.deepEqual(optionsOf('rules', 'game'), []);
  assert.deepEqual(optionsOf('outside', 'game'), []);
  const placed = GROUPS.flatMap((g) => optionsOf(g, 'defaults')).concat(optionsOf('advanced', 'game').filter((k) => k === 'applicationId'));
  assert.deepEqual([...placed].sort(), [...Object.keys(OPTIONS)].sort());
});

test('override, effective value and reset', () => {
  let over = {};
  assert.equal(isOverridden(over, 'privacy'), false);
  over = setOverride(over, 'privacy', 'generic');
  assert.equal(isOverridden(over, 'privacy'), true);
  assert.equal(effectiveDiscord(DEFAULT_DISCORD, over).privacy, 'generic');
  assert.equal(effectiveDiscord(DEFAULT_DISCORD, over).timer, 'session');
  assert.equal(DEFAULT_DISCORD.privacy, 'full');
  over = setOverride(over, 'timer', 'none');
  assert.equal(overrideCount(over), 2);
  over = resetOverride(over, 'privacy');
  assert.equal(isOverridden(over, 'privacy'), false);
  assert.equal(effectiveDiscord(DEFAULT_DISCORD, over).privacy, 'full');
  assert.deepEqual(resetAll(), {});
});

test('an override never aliases the value it was given', () => {
  const buttons = [{ kind: 'website' }, { kind: 'none' }] as const;
  const over = setOverride({}, 'buttons', [{ ...buttons[0] }, { ...buttons[1] }]);
  const effective = effectiveDiscord(DEFAULT_DISCORD, over);
  effective.buttons[0].kind = 'none';
  assert.equal(over.buttons?.[0].kind, 'website');
});

test('parsing drops unknown keys and bad values', () => {
  const parsed = parseDiscordOverrides({
    privacy: 'generic', timer: 'weekly', nope: 1, idleHideMinutes: 0, achievementFlashSeconds: 10,
    hideAdult: true, browsing: true,
    rules: [{ kind: 'tag', value: ' Horror ', privacy: 'off' }, { kind: 'x', value: 'a', privacy: 'off' }, 3],
    applicationId: '12ab', line1: { preset: 'custom', template: '{title}!' },
    buttons: [{ kind: 'custom', label: 'Hi', url: 'https://a.b' }, { kind: 'bogus' }],
  });
  assert.deepEqual(parsed, {
    privacy: 'generic',
    achievementFlashSeconds: 10,
    line1: { preset: 'custom', template: '{title}!' },
    buttons: [{ kind: 'custom', label: 'Hi', url: 'https://a.b' }, { kind: 'none' }],
  });
  assert.deepEqual(parseDiscordOverrides(null), {});
  assert.deepEqual(parseDiscordOverrides([1]), {});
});

test('a game cannot override rules, hide adult or browsing; the defaults keep them', () => {
  const raw = { rules: [{ kind: 'tag', value: 'Horror', privacy: 'off' }], hideAdult: true, browsing: true, timer: 'none' };
  assert.deepEqual(parseDiscordOverrides(raw), { timer: 'none' });
  const defaults = parseDiscordSettings(raw);
  assert.equal(defaults.hideAdult, true);
  assert.equal(defaults.browsing, true);
  assert.equal(defaults.rules[0]?.value, 'Horror');
});

test('hide when idle takes at least one minute', () => {
  assert.equal(parseDiscordSettings({ idleHideMinutes: 0 }).idleHideMinutes, null);
  assert.deepEqual(parseDiscordOverrides({ idleHideMinutes: 0 }), {});
  assert.equal(parseDiscordSettings({ idleHideMinutes: 1 }).idleHideMinutes, 1);
});

test('parseDiscordSettings fills every missing key with the default', () => {
  assert.deepEqual(parseDiscordSettings({}), DEFAULT_DISCORD);
  assert.equal(parseDiscordSettings({ browsing: true }).browsing, true);
  assert.equal(parseDiscordSettings({ privacy: 'x' }).privacy, 'full');
  assert.equal(parseDiscordSettings({ idleHideMinutes: null }).idleHideMinutes, null);
  assert.equal(parseDiscordSettings({ idleHideMinutes: 15 }).idleHideMinutes, 15);
});

// Svelte $state values are proxies, which structuredClone refuses (the Edit Game tab binds one).
test('effective value and setOverride accept proxied values', () => {
  const proxied = new Proxy({ timer: 'none' as const, rules: [{ kind: 'tag' as const, value: 'rpg', privacy: 'off' as const }] }, {});
  const settings = effectiveDiscord(defaultDiscord(), proxied);
  assert.equal(settings.timer, 'none');
  assert.equal(settings.rules[0]?.value, 'rpg');
  const next = setOverride({}, 'rules', new Proxy([{ kind: 'collection' as const, value: 'x', privacy: 'generic' as const }], {}));
  assert.equal(next.rules?.[0]?.kind, 'collection');
});

test('values the lapis-discord schemas accept are not dropped on read', () => {
  const long = 'x'.repeat(512);
  const read = parseDiscordSettings({
    fallbackText: long,
    smallImageText: long,
    largeImageText: long,
    line1: { preset: 'custom', template: long },
    rules: [{ kind: 'tag', value: 'y'.repeat(128), privacy: 'off' }],
    idleHideMinutes: 5000,
    achievementFlashSeconds: 900,
  });
  assert.equal(read.fallbackText, long);
  assert.equal(read.smallImageText, long);
  assert.equal(read.largeImageText, long);
  assert.equal(read.line1.template, long);
  assert.equal(read.rules.length, 1);
  assert.equal(read.idleHideMinutes, 5000);
  assert.equal(read.achievementFlashSeconds, 900);
  assert.equal(parseDiscordSettings({ fallbackText: 'x'.repeat(513) }).fallbackText, 'In game');
  assert.equal(parseDiscordSettings({ idleHideMinutes: 0 }).idleHideMinutes, null);
});

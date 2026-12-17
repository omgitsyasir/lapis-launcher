// Fixture: omgitsyasir/lapis-extensions-official fixtures/discord/token-cases.json @ lapis-discord-v0.1.0-beta.4, sha256 9a73c633c399d31c92fc714b0b0b04bade57bde902b9e118d071b7aeb710d162 (LF line ends).
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { byteCompare, resolveDisplay, statusText } from '../../src/lib/discord-presence-text.ts';
import type { PresenceTables } from '../../src/lib/discord-presence-text.ts';
import { EXAMPLE_SAMPLE, STEAM_STATUS_TOKEN, withTableStatus } from '../../src/lib/discord-sample.ts';

interface Case {
  name: string;
  richPresence: Record<string, string>;
  unresolved: 'hide' | 'fallback' | 'raw';
  fallbackText?: string;
  steamFields?: string;
  format?: string;
  expected: string | null;
}

const fixture = JSON.parse(readFileSync('scripts/tests/fixtures/discord/token-cases.json', 'utf8')) as {
  version: number;
  tables: PresenceTables;
  cases: Case[];
};

test('the vendored fixture is version 3', () => {
  assert.equal(fixture.version, 3);
  assert.ok(fixture.cases.length > 50);
});

for (const c of fixture.cases) {
  test(`token case: ${c.name}`, () => {
    const tables = { ...fixture.tables, ...(c.format === undefined ? {} : { format: c.format }) };
    const shown = statusText(c.richPresence, tables, {
      steamFields: c.steamFields,
      unresolved: c.unresolved,
      fallbackText: c.fallbackText ?? '',
    });
    assert.equal(shown, c.expected);
  });
}

test('no table at all: every steam_display is unresolved, the plain status still shows', () => {
  const options = { unresolved: 'fallback' as const, fallbackText: 'Playing' };
  assert.equal(statusText({ steam_display: '#Status_Lobby' }, null, options), 'Playing');
  assert.equal(statusText({ status: 'Chilling' }, null, options), 'Chilling');
});

test('duplicate normalised names: the last in byte-sorted original order wins, not JSON order', () => {
  const upperFirst = { format: 'steam-rich-presence', tokens: { '#STATUS': 'upper', '#status': 'lower' } };
  const lowerFirst = { format: 'steam-rich-presence', tokens: { '#status': 'lower', '#STATUS': 'upper' } };
  // '#S' (0x53) sorts before '#s' (0x73), so '#status' wins either way.
  assert.equal(resolveDisplay('#Status', {}, upperFirst), 'lower');
  assert.equal(resolveDisplay('#Status', {}, lowerFirst), 'lower');
  assert.ok(byteCompare('#STATUS', '#status') < 0);
});

test('byteCompare orders by UTF-8 bytes, not UTF-16 units', () => {
  // U+FF5E is one UTF-16 unit above the surrogates of U+1F600, but sorts below it in UTF-8.
  assert.ok(byteCompare('～', '\u{1F600}') < 0);
  assert.ok('～' > '\u{1F600}');
});

test('the preview resolves a #token status with the game table, else the unresolved setting', async () => {
  const { defaultDiscord } = await import('../../src/lib/discord-defaults.ts');
  const { previewModel } = await import('../../src/lib/discord-preview.ts');

  const { createMockPresenceText } = await import('../../src/lib/adapter/mock-presence-text.ts');
  const games = [{ id: 'a', canonicalId: 'steam:10' }, { id: 'b', canonicalId: 'steam:20' }];
  const api = createMockPresenceText({ games: () => games, game: () => ({}) });
  const table = await api.presenceText('a', 'en');
  assert.equal(await api.presenceText('b', 'en'), null);
  const sample = { ...EXAMPLE_SAMPLE, status: '#Status_MainMenu' };
  const line2 = { preset: 'status' as const, template: '' };
  const hide = { ...defaultDiscord(), line2, unresolved: 'hide' as const };
  assert.equal(previewModel(hide, sample, table).line2, 'Browsing the main menu, level 3');
  assert.equal(previewModel(hide, sample, null).line2, null);
  assert.equal(previewModel({ ...hide, unresolved: 'raw' }, sample, null).line2, '#Status_MainMenu');
  // A table that names no such token leaves the status unresolved.
  assert.equal(previewModel(hide, { ...sample, status: '#Nope' }, table).line2, null);
  // The text stays text: nothing in it is read as markup.
  const markup = { format: 'steam-rich-presence', tokens: { '#Status_MainMenu': '<b>x</b>' } };
  assert.equal(previewModel(hide, sample, markup).line2, '<b>x</b>');
});

test('a real game shows a status token only when its table has one', () => {
  const plain = { ...EXAMPLE_SAMPLE };
  assert.equal(withTableStatus(plain, null).status, plain.status);
  assert.equal(withTableStatus(plain, { format: 'template', tokens: { '#A': 'a' } }).status, plain.status);
  assert.equal(withTableStatus(plain, { format: 'steam-rich-presence', tokens: {} }).status, plain.status);
  const lobby = { format: 'steam-rich-presence', tokens: { '#Status_Lobby': 'In the lobby' } };
  assert.equal(withTableStatus(plain, lobby).status, '#Status_Lobby');
  const both = { format: 'steam-rich-presence', tokens: { ...lobby.tokens, [STEAM_STATUS_TOKEN]: 'x' } };
  assert.equal(withTableStatus(plain, both).status, STEAM_STATUS_TOKEN);
});

test('an empty token text is found: nested it adds nothing, alone it is unresolved', () => {
  const tables: PresenceTables = {
    format: 'steam-rich-presence',
    tokens: { '#Outer': 'A{#Empty}B', '#Empty': '', '#Blank': '  ' },
    fallback: { tokens: { '#Empty': 'from fallback', '#Blank': 'from fallback' } },
  };
  assert.equal(resolveDisplay('#Outer', {}, tables), 'AB');
  assert.equal(resolveDisplay('#Empty', {}, tables), null);
  assert.equal(resolveDisplay('#Blank', {}, tables), null);
});

test('a name is trimmed, then every leading # is stripped, then it is trimmed again', () => {
  const tables: PresenceTables = { format: 'steam-rich-presence', tokens: { '# x': 'spaced', '#x': 'tight' } };
  assert.equal(resolveDisplay('  ##x ', {}, tables), 'tight');
  assert.equal(resolveDisplay('# x', {}, tables), 'tight');
});

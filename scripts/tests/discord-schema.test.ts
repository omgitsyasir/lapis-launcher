import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  applicationIdProblem, buttonNeeds, parseSteamKeys, savedButtons,
} from '../../src/lib/discord-complete.ts';
import { DEFAULT_DISCORD, defaultsPayload } from '../../src/lib/discord-defaults.ts';
import { OPTIONS, optionsOf } from '../../src/lib/discord-options.ts';
import { parseDiscordOverrides, parseDiscordSettings } from '../../src/lib/discord-parse.ts';
import { previewModel } from '../../src/lib/discord-preview.ts';
import { EXAMPLE_SAMPLE } from '../../src/lib/discord-sample.ts';

test('the small image hover text defaults to Lapis and the large one to the title', () => {
  assert.equal(DEFAULT_DISCORD.smallImageText, 'Lapis');
  assert.equal(DEFAULT_DISCORD.largeImageText, '{title}');
  assert.equal(parseDiscordSettings({}).smallImageText, 'Lapis');
});

test('an application id is empty or 17 to 20 digits', () => {
  for (const ok of ['', '12345678901234567', '12345678901234567890']) {
    assert.equal(applicationIdProblem(ok), null, ok);
    assert.deepEqual(parseDiscordOverrides({ applicationId: ok }), { applicationId: ok });
  }
  for (const bad of ['1', '1234567890123456', '123456789012345678901', '12345678901234567a']) {
    assert.ok(applicationIdProblem(bad), bad);
    assert.deepEqual(parseDiscordOverrides({ applicationId: bad }), {});
  }
});

test('the application id is per game: never read from or written to the defaults', () => {
  assert.equal(parseDiscordSettings({ applicationId: '12345678901234567' }).applicationId, '');
  const payload = defaultsPayload({ ...DEFAULT_DISCORD, applicationId: '12345678901234567' });
  assert.equal('applicationId' in payload, false);
  assert.equal(optionsOf('advanced', 'defaults').includes('applicationId'), false);
  assert.equal(optionsOf('advanced', 'game').includes('applicationId'), true);
  assert.equal(OPTIONS.applicationId.only, 'game');
});

test('custom button links must be https and the message names the button', () => {
  const http = { kind: 'custom' as const, label: 'Join', url: 'http://a.b' };
  assert.equal(buttonNeeds(http, 1), 'Button 2 needs a link starting with https://');
  assert.equal(buttonNeeds({ ...http, url: 'https://a.b' }, 0), null);
  assert.deepEqual(savedButtons([http, { kind: 'none' }]), [{ kind: 'none' }, { kind: 'none' }]);
  const parsed = parseDiscordSettings({ buttons: [http, { kind: 'none' }] });
  assert.deepEqual(parsed.buttons[0], { kind: 'none' });
  const sample = { ...EXAMPLE_SAMPLE };
  const model = previewModel(
    { ...DEFAULT_DISCORD, buttons: [http, { kind: 'none' }] },
    sample,
  );
  assert.deepEqual(model.buttons, []);
});

test('a Steam field name is at most 64 characters', () => {
  const long = 'x'.repeat(65);
  const ok = 'y'.repeat(64);
  assert.deepEqual(parseSteamKeys(`a, ${ok}`), { keys: ['a', ok], tooLong: false });
  assert.deepEqual(parseSteamKeys(`a, ${long}`), { keys: ['a'], tooLong: true });
  assert.deepEqual(parseDiscordSettings({ steamKeys: ['a', long] }).steamKeys, ['a']);
});

test('the member list may name the application, and the parser keeps it', () => {
  assert.equal(parseDiscordSettings({ memberList: 'appName' }).memberList, 'appName');
  assert.equal(previewModel({ ...DEFAULT_DISCORD, memberList: 'appName' }, EXAMPLE_SAMPLE).memberLine, 'Playing Your game');
});

test('the large image hover text is rendered for the Full level', () => {
  const model = previewModel({ ...DEFAULT_DISCORD, largeImageText: '{title} on {platform}' }, EXAMPLE_SAMPLE);
  assert.equal(model.largeImage.text, 'Your game on Windows');
  assert.equal(previewModel(DEFAULT_DISCORD, EXAMPLE_SAMPLE).largeImage.text, 'Your game');
});

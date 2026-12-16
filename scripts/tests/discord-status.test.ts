import assert from 'node:assert/strict';
import { test } from 'node:test';
import { hasLibraryPermission, parseDiscordStatus, problemView, statusChip } from '../../src/lib/discord-status.ts';
import type { DiscordStatus } from '../../src/lib/discord-types.ts';

const status = (extra: Partial<DiscordStatus>): DiscordStatus =>
  ({ discord: 'connected', showing: true, extension: 'running', ...extra });

test('the chip reads the three states', () => {
  assert.deepEqual(statusChip(status({})), { tone: 'installed', label: 'Connected \u00b7 showing' });
  assert.deepEqual(statusChip(status({ showing: false })), { tone: 'neutral', label: 'Connected \u00b7 hidden' });
  assert.equal(statusChip(status({ discord: 'disconnected', showing: false })).label, 'Discord not running');
});

test('an extension that cannot be asked is a state of its own', () => {
  assert.equal(statusChip(status({ extension: 'notRunning', discord: 'disconnected' })).label, 'Extension not running');
  assert.equal(statusChip(status({ extension: 'notInstalled', discord: 'disconnected' })).label, 'Extension not installed');
});

test('a statusChanged notification is read in the shape of status', () => {
  const problem = { code: 'discord.application-id-missing', message: 'No id' };
  assert.deepEqual(parseDiscordStatus({ discord: 'disconnected', showing: false, problem }), {
    discord: 'disconnected', showing: false, problem, extension: 'running',
  });
  assert.equal(parseDiscordStatus({ discord: 'maybe', showing: true }), null);
  assert.equal(parseDiscordStatus(null), null);
});

test('each problem code has its own fix, by exact code', () => {
  const view = (code: string, granted = false) => problemView({ code, message: 'From the extension' }, granted);
  assert.equal(view('discord.application-id-missing').fix, 'open-game');
  assert.equal(view('discord.library-missing', false).fix, 'open-extensions');
  const old = view('discord.library-missing', true);
  assert.equal(old.fix, null);
  assert.match(old.message, /^Update Lapis/);
  // A build issue and a code not known yet show the extension's message and no fix.
  assert.deepEqual(view('discord.invalid-setting'), { message: 'From the extension', fix: null });
  assert.deepEqual(view('discord.permission-missing'), { message: 'From the extension', fix: null });
  assert.deepEqual(view('something.else'), { message: 'From the extension', fix: null });
});

test('the library permission is read from the extension\'s permission list', () => {
  assert.equal(hasLibraryPermission(['network', 'library']), true);
  assert.equal(hasLibraryPermission(['network']), false);
  assert.equal(hasLibraryPermission(undefined), false);
});

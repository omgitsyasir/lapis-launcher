import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import {
  assetName,
  expectedHash,
  parsePins,
  parseSums,
  platformKey,
  releaseUrl,
  targetPath,
} from '../release/bundled-pins.ts';

const realFile = JSON.parse(readFileSync('src-tauri/bundled-extensions.json', 'utf8'));
const pin = { id: 'x-ext', repo: 'o/r', tag: 'v1' };
const file = (extensions: unknown, version: unknown = 1) => ({ version, extensions });

test('parsePins accepts the committed pin file', () => {
  const pins = parsePins(realFile);
  assert.deepEqual(
    pins.map((p) => p.id),
    ['lapis-meta-steam', 'lapis-discord', 'lapis-p2p', 'lapis-p2p-sync', 'lapis-p2p-friends', 'lapis-remote-store', 'lapis-emu-steam', 'lapis-hud'],
  );
});

test('lapis-discord is pinned to the release whose presence-text rules the launcher vendors', () => {
  const discord = parsePins(realFile).find((p) => p.id === 'lapis-discord');
  assert.equal(discord?.tag, 'lapis-discord-v0.1.0-beta.4');
});

test('parsePins rejects bad input', () => {
  assert.throws(() => parsePins(file([pin], 2)), /version/);
  assert.throws(() => parsePins(file([pin, pin])), /duplicate/);
  assert.throws(() => parsePins(file([{ ...pin, id: '../evil' }])), /bad id/);
  assert.throws(() => parsePins(file([{ ...pin, repo: 'nope' }])), /owner\/name/);
  assert.throws(() => parsePins(file([{ id: 'a', repo: 'o/r' }])), /tag/);
  assert.throws(() => parsePins(file([])), /non-empty/);
});

test('platformKey maps node platforms', () => {
  assert.equal(platformKey('win32'), 'windows');
  assert.equal(platformKey('linux'), 'linux');
  assert.throws(() => platformKey('darwin'), /unsupported/);
});

test('releaseUrl and assetName build plain github URLs', () => {
  const emu = { id: 'lapis-emu-steam', repo: 'omgitsyasir/lapis-emu', tag: 'v0.1.0' };
  assert.equal(
    releaseUrl(emu, assetName('windows')),
    'https://github.com/omgitsyasir/lapis-emu/releases/download/v0.1.0/lapis-extension-windows.zip',
  );
  assert.equal(assetName('linux'), 'lapis-extension-linux.zip');
});

test('parseSums handles text and binary forms, CRLF, blanks and uppercase', () => {
  const a = 'a'.repeat(64);
  const b = 'b'.repeat(64);
  const sums = parseSums(`${a}  one.zip\r\n\r\n${b.toUpperCase()} *two.zip\n`);
  assert.equal(sums.get('one.zip'), a);
  assert.equal(sums.get('two.zip'), b);
  assert.throws(() => parseSums('nonsense line'), /malformed/);
  assert.throws(() => parseSums('abc  short.zip'), /malformed/);
});

test('expectedHash throws for a missing asset; targetPath joins', () => {
  assert.throws(() => expectedHash(new Map(), 'x.zip'), /not listed/);
  assert.match(targetPath('out', 'lapis-hud'), /lapis-hud\.zip$/);
});

const SEMVER = '\\d+\\.\\d+\\.\\d+(?:-[0-9A-Za-z.-]+)?(?:\\+[0-9A-Za-z.-]+)?';
const escape = (text: string) => text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

/** The version a tag carries for `id`: `<id>-v<semver>` or a plain `v<semver>`; else `null`. */
const tagVersion = (tag: string, id: string): string | null => {
  const match = new RegExp(`^(?:${escape(id)}-)?v(${SEMVER})$`).exec(tag);
  return match ? (match[1] ?? null) : null;
};

test('every pin tag is <id>-v<semver> or a plain v<semver>', () => {
  for (const { id, tag } of parsePins(realFile)) {
    assert.notEqual(tagVersion(tag, id), null, `${id}: ${tag}`);
  }
  assert.equal(tagVersion('lapis-p2p-sync-v0.1.0-beta.1', 'lapis-p2p-sync'), '0.1.0-beta.1');
  assert.equal(tagVersion('v0.2.0', 'lapis-hud'), '0.2.0');
  assert.equal(tagVersion('other-v0.2.0', 'lapis-hud'), null);
});

test('no pin tag is matched by another pin id prefix followed by a version', () => {
  const pins = parsePins(realFile);
  for (const a of pins) {
    for (const b of pins.filter((item) => item.id !== a.id)) {
      // `lapis-p2p-` must not take `lapis-p2p-sync-v...`: what follows the prefix must not be a version.
      const rest = b.tag.startsWith(`${a.id}-`) ? b.tag.slice(a.id.length + 1) : null;
      const taken = rest !== null && new RegExp(`^v${SEMVER}$`).test(rest);
      assert.equal(taken, false, `${a.id} would take ${b.tag}`);
    }
  }
  assert.equal(tagVersion('lapis-p2p-sync-v0.1.0', 'lapis-p2p'), null);
});

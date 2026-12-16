import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';
import { fixManifest, type Asset } from './fix-latest-json.ts';

const here = (name: string): string => fileURLToPath(new URL(name, import.meta.url));
const draft = (): { version: string; platforms: Record<string, { url: string; signature: string }> } =>
  JSON.parse(readFileSync(here('fixtures/latest.draft.json'), 'utf8'));
const assets: Asset[] = [
  { id: 101, name: 'Lapis Launcher_0.1.0_x64-setup.exe' },
  { id: 102, name: 'Lapis Launcher_0.1.0_amd64.AppImage' },
];
const opts = { repo: 'omgitsyasir/lapis-launcher', tag: 'v0.1.0', assets };

test('rewrites every URL to the public download URL', () => {
  const fixed = fixManifest(draft(), opts);
  const base = 'https://github.com/omgitsyasir/lapis-launcher/releases/download/v0.1.0/';
  assert.equal(fixed.platforms['windows-x86_64'].url, `${base}Lapis%20Launcher_0.1.0_x64-setup.exe`);
  assert.equal(fixed.platforms['linux-x86_64-appimage'].url, `${base}Lapis%20Launcher_0.1.0_amd64.AppImage`);
  assert.equal(Object.keys(fixed.platforms).length, 4);
});

test('accepts URLs that already use releases/download', () => {
  const m = draft();
  m.platforms['windows-x86_64'].url = 'https://github.com/x/y/releases/download/untagged-1/Lapis%20Launcher_0.1.0_x64-setup.exe';
  assert.match(fixManifest(m, opts).platforms['windows-x86_64'].url, /download\/v0\.1\.0\/Lapis%20Launcher/);
});

test('refuses a version that is not the tag', () => {
  assert.throws(() => fixManifest({ ...draft(), version: '0.2.0' }, opts), /version/);
});

test('refuses a missing linux-x86_64', () => {
  const m = draft();
  delete m.platforms['linux-x86_64'];
  assert.throws(() => fixManifest(m, opts), /linux-x86_64 is missing/);
});

test('refuses an empty signature', () => {
  const m = draft();
  m.platforms['windows-x86_64'].signature = '';
  assert.throws(() => fixManifest(m, opts), /signature is empty/);
});

test('refuses an asset id that is not in the list', () => {
  const m = draft();
  m.platforms['linux-x86_64'].url = 'https://api.github.com/repos/o/r/releases/assets/999';
  assert.throws(() => fixManifest(m, opts), /does not point at an asset/);
});

test('the CLI exits 1 on invalid JSON and 0 on a good manifest', () => {
  const dir = mkdtempSync(join(tmpdir(), 'latest-'));
  const [file, list] = [join(dir, 'latest.json'), join(dir, 'assets.json')];
  const run = (): number | null =>
    spawnSync(process.execPath, [here('fix-latest-json.ts'), file, list, opts.repo, opts.tag]).status;
  writeFileSync(list, JSON.stringify(assets));
  writeFileSync(file, '{ not json');
  assert.equal(run(), 1);
  writeFileSync(file, readFileSync(here('fixtures/latest.draft.json')));
  assert.equal(run(), 0);
  assert.match(readFileSync(file, 'utf8'), /releases\/download\/v0\.1\.0/);
});

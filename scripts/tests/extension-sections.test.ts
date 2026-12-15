import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createMockInstalls } from '../../src/lib/adapter/mock-installs.ts';
import {
  canUninstall, parseRepoInput, permissionLines, sourceLabel, splitBySource,
} from '../../src/lib/extension-sections.ts';
import { mockExtensions } from '../../src/lib/mock/extensions.ts';
import type { EngineEvent, ExtensionSource, InstalledExtension } from '../../src/lib/types.ts';

const make = (over: Partial<InstalledExtension> & { id: string }): InstalledExtension => ({
  displayName: over.id, version: '1.0.0', kind: 'Acquisition', enabled: false, isExecutable: false,
  folder: '', permissions: [], problem: null, provides: [], sourceKey: 'folder', source: 'folder',
  installedAt: '', ...over,
});

test('splitBySource separates bundled from the rest and sorts by name', () => {
  const list = [
    make({ id: 'b', displayName: 'beta', source: 'github' }),
    make({ id: 'z', displayName: 'Zed', source: 'bundled' }),
    make({ id: 'a', displayName: 'Alpha', source: 'bundled' }),
    make({ id: 'c', displayName: 'Charlie', source: 'file' }),
    make({ id: 'd', displayName: 'alpha two', source: 'folder' }),
  ];
  const { official, added } = splitBySource(list);
  assert.deepEqual(official.map((e) => e.id), ['a', 'z']);
  assert.deepEqual(added.map((e) => e.id), ['d', 'b', 'c']);
  assert.deepEqual(splitBySource([]), { official: [], added: [] });
});

test('canUninstall is false only for bundled', () => {
  for (const source of ['github', 'file', 'folder'] as ExtensionSource[]) {
    assert.equal(canUninstall(make({ id: 'x', source })), true);
  }
  assert.equal(canUninstall(make({ id: 'x', source: 'bundled' })), false);
});

test('permissionLines lists a program first, then each permission, or says none', () => {
  assert.deepEqual(permissionLines(make({ id: 'x' })), ['Asks for no permissions']);
  assert.deepEqual(permissionLines(make({ id: 'x', isExecutable: true })), ['Runs a program on this computer']);
  assert.deepEqual(
    permissionLines(make({ id: 'x', isExecutable: true, permissions: ['network', 'server', 'gameFiles'] })),
    [
      'Runs a program on this computer',
      'Use the network',
      'Accept connections from other devices',
      'Read and change game files',
    ],
  );
  assert.deepEqual(permissionLines(make({ id: 'x', permissions: ['gameFiles'] })), ['Read and change game files']);
});

test('sourceLabel names each source', () => {
  assert.equal(sourceLabel('bundled'), 'Official');
  assert.equal(sourceLabel('github'), 'GitHub');
  assert.equal(sourceLabel('file'), 'File');
  assert.equal(sourceLabel('folder'), 'Folder');
});

test('parseRepoInput accepts owner/repo and GitHub addresses, refuses the rest', () => {
  assert.equal(parseRepoInput('owner/repo'), 'owner/repo');
  assert.equal(parseRepoInput('  owner/repo  '), 'owner/repo');
  assert.equal(parseRepoInput('https://github.com/owner/some-ext'), 'owner/some-ext');
  assert.equal(parseRepoInput('https://github.com/owner/repo.git'), 'owner/repo');
  assert.equal(parseRepoInput('https://github.com/owner/repo/'), 'owner/repo');
  assert.equal(parseRepoInput('github.com/owner/repo'), 'owner/repo');
  assert.equal(parseRepoInput('owner/repo/'), 'owner/repo');
  assert.equal(parseRepoInput('https://github.com/owner/repo/releases/tag/x'), 'owner/repo');
  assert.equal(parseRepoInput('owner/repo/releases'), 'owner/repo');
  for (const junk of ['', 'owner', 'owner/', '/repo', 'a/b/c', 'https://example.com/owner/repo', 'not a repo']) {
    assert.equal(parseRepoInput(junk), null, junk);
  }
});

function mock(running = false) {
  const overview = mockExtensions();
  const events: EngineEvent[] = [];
  const api = createMockInstalls(overview, (event) => void events.push(event), () => running);
  return { overview, events, api };
}
const code = (promise: Promise<unknown>) => promise.then(() => null, (e: { code: string }) => e.code);

test('mock uninstall refuses a bundled extension and removes an added one', async () => {
  const { overview, events, api } = mock();
  assert.equal(await code(api.uninstallExtension('lapis-hud')), 'extension.bundled');
  assert.equal(await code(api.uninstallExtension('nope')), 'extension.notFound');
  await api.uninstallExtension('lapis-meta-igdb');
  assert.equal(overview.extensions.some((e) => e.id === 'lapis-meta-igdb'), false);
  assert.deepEqual(events, [{ type: 'extensionsChanged' }]);
});

test('mock uninstall of an overlay or companion fails while a game runs', async () => {
  const { overview, api } = mock(true);
  assert.equal(await code(api.uninstallExtension('lapis-emu-epic')), 'extension.inUse');
  await api.uninstallExtension('lapis-meta-igdb');
  assert.equal(overview.extensions.some((e) => e.id === 'lapis-meta-igdb'), false);
});

test('mock folder, file and github installs record their source and stay disabled', async () => {
  const { api } = mock();
  const folder = await api.installExtensionFolder('C:\\Projects\\My Ext');
  assert.deepEqual([folder.source, folder.enabled, folder.id], ['folder', false, 'my-ext']);
  const file = await api.installExtensionFile('C:\\Downloads\\thing.zip');
  assert.deepEqual([file.source, file.enabled, file.id], ['file', false, 'thing']);
  const repo = await api.installExtension({ repo: 'owner/some-ext' });
  assert.deepEqual([repo.source, repo.enabled, repo.id], ['github', false, 'some-ext']);
  const prefixed = await api.installExtension({ repo: 'owner/pack', tagPrefix: 'pack-one-' });
  assert.equal(prefixed.id, 'pack-one');
  assert.equal(await code(api.installExtensionFolder('C:\\x\\fail')), 'extension.invalidManifest');
});

test('mock install over a bundled id from another source is a conflict', async () => {
  const { api } = mock();
  assert.equal(await code(api.installExtension({ repo: 'o/r', tagPrefix: 'lapis-hud' })), 'extension.sourceConflict');
});

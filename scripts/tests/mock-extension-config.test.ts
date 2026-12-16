import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createMockExtensionConfig } from '../../src/lib/adapter/mock-extension-config.ts';
import { mockExtensions } from '../../src/lib/mock/extensions.ts';
import { mockRegistry, overlayDeclaration } from '../../src/lib/mock/registry.ts';
import type { EngineEvent } from '../../src/lib/types.ts';

const code = (promise: Promise<unknown>) =>
  promise.then(() => null, (error: { code: string }) => error.code);

function configApi() {
  const events: EngineEvent[] = [];
  const api = createMockExtensionConfig({
    overview: mockExtensions(), emit: (event) => void events.push(event),
  });
  return { api, events };
}

test('extension config: unknown ids and extensions without a schema are refused', async () => {
  const { api } = configApi();
  assert.equal(await code(api.extensionConfig('nope')), 'extension.notFound');
  assert.equal(await code(api.setExtensionConfig('nope', {})), 'extension.notFound');
  assert.equal(await code(api.setExtensionConfig('lapis-hud', {})), 'extension.noConfig');
  assert.deepEqual(await api.extensionConfig('lapis-hud'), {
    schema: null, value: {}, secretsSet: [], secretStoreAvailable: true,
  });
});

test('extension config: defaults are filled in on read, ids match in any case', async () => {
  const { api } = configApi();
  const read = await api.extensionConfig('LAPIS-META-STEAM');
  assert.deepEqual(read.value, { language: 'en', includeAdult: false, maxResults: 20 });
  assert.deepEqual(Object.keys(read.schema?.properties ?? {}), ['webApiKey', 'language', 'includeAdult', 'maxResults']);
});

test('extension config: the engine words and pointers, nothing stored on failure, no event', async () => {
  const { api, events } = configApi();
  const bad = await api.setExtensionConfig('lapis-meta-steam', { maxResults: 99, webApiKey: 'nope', language: 'xx' })
    .then(() => null, (error: { code: string; message: string }) => error);
  assert.equal(bad?.code, 'extension.invalidConfig');
  assert.equal(
    bad?.message,
    "invalid config for extension 'lapis-meta-steam': /webApiKey: must match the pattern; /language: must be one of the listed values; /maxResults: must be at most 50",
  );
  assert.equal(await code(api.setExtensionConfig('lapis-meta-steam', { maxResults: 1.5 })), 'extension.invalidConfig');
  assert.equal((await api.extensionConfig('lapis-meta-steam')).value.maxResults, 20);
  assert.deepEqual(events, []);
});

test('extension config: a valid save strips the secret, keeps the rest and emits the event', async () => {
  const { api, events } = configApi();
  const key = 'a'.repeat(32);
  const saved = await api.setExtensionConfig('lapis-meta-steam', { webApiKey: key, maxResults: 7, language: 'de' });
  assert.deepEqual(saved.value, { language: 'de', includeAdult: false, maxResults: 7 });
  assert.equal('webApiKey' in (await api.extensionConfig('lapis-meta-steam')).value, false);
  assert.deepEqual(events, [{ type: 'extensionConfigChanged', id: 'lapis-meta-steam' }]);
});

test('extension config secrets: set, untouched and clear round trip; values are never returned', async () => {
  const { api } = configApi();
  const key = 'a'.repeat(32);
  const steam = 'lapis-meta-steam';
  assert.deepEqual((await api.extensionConfig(steam)).secretsSet, []);
  const set = await api.setExtensionConfig(steam, { webApiKey: key, language: 'de' });
  assert.deepEqual(set.secretsSet, ['/webApiKey']);
  assert.equal(JSON.stringify(set).includes(key), false);
  assert.equal(JSON.stringify(await api.extensionConfig(steam)).includes(key), false);
  // Absent leaves it, and the other settings still change.
  const untouched = await api.setExtensionConfig(steam, { language: 'fr' });
  assert.deepEqual([untouched.secretsSet, untouched.value.language], [['/webApiKey'], 'fr']);
  const cleared = await api.setExtensionConfig(steam, { webApiKey: null, language: 'fr' });
  assert.deepEqual(cleared.secretsSet, []);
  assert.equal((await api.extensionConfig(steam)).secretStoreAvailable, true);
});

test('extension config secrets: a set value is checked with the rest, a clear is not', async () => {
  const { api, events } = configApi();
  const bad = await api.setExtensionConfig('lapis-meta-steam', { webApiKey: 'nope' })
    .then(() => null, (error: { code: string; message: string }) => error);
  assert.equal(bad?.code, 'extension.invalidConfig');
  assert.match(bad?.message ?? '', /\/webApiKey: must match the pattern/);
  assert.deepEqual((await api.extensionConfig('lapis-meta-steam')).secretsSet, []);
  assert.deepEqual(events, []);
  await api.setExtensionConfig('lapis-meta-steam', { webApiKey: null });
});

test('extension config secrets: an unavailable keychain refuses set and clear and changes nothing', async () => {
  const events: EngineEvent[] = [];
  const api = createMockExtensionConfig({
    overview: mockExtensions(), emit: (event) => void events.push(event), secretStoreAvailable: false,
  });
  const steam = 'lapis-meta-steam';
  const read = await api.extensionConfig(steam);
  assert.deepEqual([read.secretsSet, read.secretStoreAvailable], [[], false]);
  const key = 'a'.repeat(32);
  assert.equal(await code(api.setExtensionConfig(steam, { webApiKey: key, maxResults: 3 })), 'extension.secretStoreUnavailable');
  assert.equal(await code(api.setExtensionConfig(steam, { webApiKey: null, maxResults: 3 })), 'extension.secretStoreUnavailable');
  assert.equal((await api.extensionConfig(steam)).value.maxResults, 20);
  assert.deepEqual(events, []);
  // A change without a secret member still succeeds.
  const saved = await api.setExtensionConfig(steam, { maxResults: 3 });
  assert.equal(saved.value.maxResults, 3);
  assert.equal(saved.secretStoreAvailable, false);
});

test('mock overlay roles: the registry lists enabled packs with their role, disabled ones fall back', () => {
  const overview = mockExtensions();
  const registry = mockRegistry(overview);
  const find = (id: string) => overview.extensions.find((item) => item.id === id)!;
  const steam = registry.overlay.find((entry) => entry.extensionId === 'lapis-emu-steam');
  assert.deepEqual([steam?.role, steam?.emulates], ['emulator', 'steam']);
  assert.equal(registry.overlay.some((entry) => entry.extensionId === 'lapis-emu-epic'), false);
  assert.deepEqual(overlayDeclaration(find('lapis-emu-epic'), registry), { role: 'emulator', emulates: 'epic', prepare: false });
  assert.deepEqual(overlayDeclaration(find('lapis-emu-steam'), registry), { role: 'emulator', emulates: 'steam', prepare: false });
  assert.deepEqual([steam?.prepare, steam?.prepareOptional], [false, false]);
});

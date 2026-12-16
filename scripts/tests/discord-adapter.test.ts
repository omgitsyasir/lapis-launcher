import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createMockGameSettings } from '../../src/lib/adapter/mock-game-settings.ts';
import { createMockExtensionConfig } from '../../src/lib/adapter/mock-extension-config.ts';
import { tauriDiscord, needsCore } from '../../src/lib/adapter/tauri-discord.ts';
import { defaultDiscord } from '../../src/lib/discord-defaults.ts';
import { parseDiscordSettings } from '../../src/lib/discord-parse.ts';
import { mockExtensions } from '../../src/lib/mock/extensions.ts';
import { mockRegistry } from '../../src/lib/mock/registry.ts';

const code = (promise: Promise<unknown>) =>
  promise.then(() => null, (error: { code: string }) => error.code);

function host() {
  return createMockGameSettings({
    game: (id) => {
      if (id !== 'g') throw { code: 'game.notFound', message: 'No such game.' };
      return {};
    },
  });
}

test('game settings: empty by default, replaced as a whole, empty set clears', async () => {
  const api = host();
  assert.deepEqual(await api.gameExtensionSettings('g', 'lapis-discord'), {});
  const saved = await api.setGameExtensionSettings('g', 'lapis-discord', { privacy: 'off', timer: 'none' });
  assert.deepEqual(saved, { privacy: 'off', timer: 'none' });
  await api.setGameExtensionSettings('g', 'Lapis-Discord', { privacy: 'generic' });
  assert.deepEqual(await api.gameExtensionSettings('g', 'lapis-discord'), { privacy: 'generic' });
  assert.deepEqual(await api.gameExtensionSettings('g', 'other'), {});
  await api.setGameExtensionSettings('g', 'lapis-discord', {});
  assert.deepEqual(await api.gameExtensionSettings('g', 'lapis-discord'), {});
});

test('game settings: an unknown game is game.notFound', async () => {
  const api = host();
  assert.equal(await code(api.gameExtensionSettings('nope', 'lapis-discord')), 'game.notFound');
  assert.equal(await code(api.setGameExtensionSettings('nope', 'lapis-discord', {})), 'game.notFound');
});

test('the live adapter needs core beta.10', async () => {
  assert.equal(await code(tauriDiscord.gameExtensionSettings('g', 'lapis-discord')), 'lapis.needsCore');
  assert.equal(await code(tauriDiscord.setGameExtensionSettings('g', 'lapis-discord', {})), 'lapis.needsCore');
  assert.equal(await code(needsCore()), 'lapis.needsCore');
});

test('the mock has a bundled, enabled Discord service whose config holds every option', async () => {
  const found = mockExtensions().extensions.find((item) => item.id === 'lapis-discord');
  assert.equal(found?.kind, 'Service');
  assert.equal(found?.enabled, true);
  assert.equal(found?.source, 'bundled');
  const overview = mockExtensions();
  const api = createMockExtensionConfig({ overview, emit: () => {} });
  assert.ok(mockRegistry(overview).service.some((entry) => entry.extensionId === 'lapis-discord'));
  assert.deepEqual(parseDiscordSettings((await api.extensionConfig('lapis-discord')).value), defaultDiscord());
  const next = { ...defaultDiscord(), privacy: 'generic' as const, idleHideMinutes: 15, browsing: true };
  const stored = await api.setExtensionConfig('lapis-discord', next);
  assert.deepEqual(parseDiscordSettings(stored.value), next);
  assert.equal(
    await code(api.setExtensionConfig('lapis-discord', { privacy: 'sideways' })),
    'extension.invalidConfig',
  );
});

test('launchRequest sends run attributes only when there are some', async () => {
  const { launchRequest } = await import('../../src/lib/launch-request.ts');
  assert.deepEqual(launchRequest('g', 'play'), { gameId: 'g', action: 'play' });
  assert.deepEqual(launchRequest('g', undefined, {}), { gameId: 'g', action: undefined });
  assert.ok(!('attributes' in launchRequest('g', 'play', {})));
  assert.deepEqual(launchRequest('g', 'play', { private: 'true' }).attributes, { private: 'true' });
});

test('the mock can report that no Discord application id is configured', async () => {
  const { discordProblemText } = await import('../../src/lib/discord-errors.ts');
  const problem = { code: 'discord.application-id-missing', message: 'No Discord application id is set.' };
  const api = createMockExtensionConfig({ overview: mockExtensions(), emit: () => {}, problems: { 'lapis-discord': problem } });
  assert.deepEqual((await api.extensionConfig('lapis-discord')).problem, problem);
  assert.equal(discordProblemText(problem), 'Discord app id not configured.');
  const fine = createMockExtensionConfig({ overview: mockExtensions(), emit: () => {} });
  assert.equal((await fine.extensionConfig('lapis-discord')).problem, undefined);
});

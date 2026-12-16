import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createMockHostSettings } from '../../src/lib/adapter/mock-host-settings.ts';
import { createMockRunAttributes } from '../../src/lib/adapter/mock-run-attributes.ts';
import { createMockStorage } from '../../src/lib/adapter/mock-storage.ts';
import { invalidSettingFields } from '../../src/lib/discord-errors.ts';
import type { EngineEvent, GameEntity, SaveLineageEntry } from '../../src/lib/types.ts';

const fail = (promise: Promise<unknown>) =>
  promise.then(() => null, (error: { code: string; data?: { paths?: string[] } }) => error);

test('storage: the snapshots clean-up frees space and touches nothing else', async () => {
  const saves = [{ saveId: 'a' }, { saveId: 'b' }] as SaveLineageEntry[];
  const mock = createMockStorage({ games: () => [], saves: () => saves });
  const before = await mock.storageUsage();
  const after = await mock.clearStorage('snapshots');
  assert.ok(after.categories.snapshots.bytes < before.categories.snapshots.bytes);
  assert.equal(after.categories.snapshots.items, before.categories.snapshots.items);
  assert.equal(after.categories.media.bytes, before.categories.media.bytes);
  assert.equal(after.categories.library.bytes, before.categories.library.bytes);
});

test('host settings: a null removes the key, a value sets it', async () => {
  const api = createMockHostSettings();
  assert.deepEqual(await api.setHostSettings({ 'appearance.scheme': 'dark', 'appearance.roundness': 8 }), {
    'appearance.scheme': 'dark', 'appearance.roundness': 8,
  });
  assert.deepEqual(await api.setHostSettings({ 'appearance.scheme': null }), { 'appearance.roundness': 8 });
  assert.deepEqual(await api.hostSettings(), { 'appearance.roundness': 8 });
});

test('host settings: too many keys or a huge value is settings.tooLarge and stores nothing', async () => {
  const api = createMockHostSettings();
  const many = Object.fromEntries(Array.from({ length: 257 }, (_, index) => [`k${index}`, 1]));
  const error = await fail(api.setHostSettings(many));
  assert.equal(error?.code, 'settings.tooLarge');
  assert.deepEqual(error?.data?.paths, ['/']);
  const big = await fail(api.setHostSettings({ blob: 'x'.repeat(17 * 1024) }));
  assert.deepEqual(big?.data?.paths, ['/blob']);
  assert.deepEqual(await api.hostSettings(), {});
});

function runs() {
  const events: EngineEvent[] = [];
  const api = createMockRunAttributes({
    game: (id) => {
      if (id !== 'g') throw { code: 'game.notFound', message: 'No such game.' };
      return {} as GameEntity;
    },
    emit: (event) => void events.push(event),
  });
  return { ...api, events };
}

test('run attributes: a run starts with them, changes emit once, and the run end clears them', async () => {
  const { api, begin, end, events } = runs();
  assert.equal((await fail(api.runAttributes('g')))?.code, 'game.notRunning');
  begin('g', { private: 'true' });
  assert.deepEqual(await api.runAttributes('g'), { private: 'true' });
  assert.deepEqual(await api.setRunAttributes('g', { private: 'true' }), { private: 'true' });
  assert.equal(events.length, 0);
  assert.deepEqual(await api.setRunAttributes('g', { private: null }), {});
  assert.equal(events.length, 1);
  assert.equal(events[0]?.type, 'runAttributesChanged');
  end('g');
  assert.equal((await fail(api.runAttributes('g')))?.code, 'game.notRunning');
});

test('run attributes: a bad key is run.invalidAttribute and changes nothing', async () => {
  const { api, begin } = runs();
  begin('g');
  const error = await fail(api.setRunAttributes('g', { private: 'true', 'Bad key': 'x' }));
  assert.equal(error?.code, 'run.invalidAttribute');
  assert.deepEqual(error?.data?.paths, ['/Bad key']);
  assert.deepEqual(await api.runAttributes('g'), {});
});

test('Discord settings errors name the fields from data.paths', () => {
  const error = { code: 'extension.invalidGameSettings', data: { paths: ['/line1/template', '/buttons/1/url', '/line1/x'] } };
  assert.deepEqual(invalidSettingFields(error), ['line1', 'buttons']);
  assert.deepEqual(invalidSettingFields({ code: 'game.notFound', data: { paths: ['/x'] } }), []);
  assert.deepEqual(invalidSettingFields({ code: 'extension.invalidGameSettings' }), []);
});

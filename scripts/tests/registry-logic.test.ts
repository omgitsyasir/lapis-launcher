import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  acquireRequest, acquisitionProviders, emulatorIds, isEmulatorEntry, metadataNamespaces,
  pickNamespace, providerLabel,
} from '../../src/lib/registry-logic.ts';
import type { CapabilityDto, RegistryDto } from '../../src/lib/registry-types.ts';

const cap = (key: string, extensionId = 'ext'): CapabilityDto => ({
  extensionId, version: '1.0.0', folder: 'x', key, permissions: [], entryPoints: [],
});
const registry = (over: Partial<RegistryDto>): RegistryDto => ({
  acquisition: [], overlay: [], metadata: [], companion: [], remote: [], service: [],
  conflicts: [], ...over,
});
const code = (work: () => unknown) => {
  try {
    work();
  } catch (error) {
    return (error as { code: string }).code;
  }
  return null;
};

test('metadataNamespaces keeps registry order, drops repeats and non-metadata keys', () => {
  const reg = registry({
    metadata: [cap('metadata:igdb'), cap('metadata:steam'), cap('metadata:igdb'), cap('other:x'), cap('metadata:')],
  });
  assert.deepEqual(metadataNamespaces(reg), ['igdb', 'steam']);
  assert.deepEqual(metadataNamespaces(registry({})), []);
});

test('pickNamespace keeps a listed choice, else the first, else null', () => {
  assert.equal(pickNamespace(['a', 'b'], 'b'), 'b');
  assert.equal(pickNamespace(['a', 'b'], 'gone'), 'a');
  assert.equal(pickNamespace(['a', 'b'], null), 'a');
  assert.equal(pickNamespace([], 'a'), null);
});

test('emulators are overlay entries with the role emulator; the key name means nothing', () => {
  const emulator: CapabilityDto = { ...cap('overlay:steam', 'emu'), role: 'emulator', emulates: 'steam' };
  const lookalike: CapabilityDto = { ...cap('overlay:x-emulator', 'fake'), role: 'patch' };
  const unlabelled = cap('overlay:y-emulator', 'old');
  assert.equal(isEmulatorEntry(emulator), true);
  assert.equal(isEmulatorEntry(lookalike), false);
  assert.equal(isEmulatorEntry(unlabelled), false);
  assert.deepEqual(emulatorIds(registry({ overlay: [lookalike, emulator, unlabelled] })), ['emu']);
});

test('acquisitionProviders leaves out p2p and reads the driver from the key', () => {
  const reg = registry({
    acquisition: [cap('acquisition:p2p', 'p2p'), cap('acquisition:depot', 'depot-ext'), cap('acquisition:depot', 'depot-ext')],
  });
  assert.deepEqual(acquisitionProviders(reg), [
    { key: 'acquisition:depot', driverKey: 'depot', extensionId: 'depot-ext' },
  ]);
});

test('providerLabel title-cases a namespace', () => {
  assert.equal(providerLabel('igdb'), 'Igdb');
  assert.equal(providerLabel('my-store'), 'My Store');
});

test('acquireRequest builds a Depot request and checks the destination', () => {
  const request = acquireRequest({ canonicalId: 'steam:620', title: 'Portal 2' }, 'depot', ' D:\\Games ');
  assert.equal(request.canonicalId, 'steam:620');
  assert.equal(request.kind, 'Depot');
  assert.equal(request.driverKey, 'depot');
  assert.equal(request.destination, 'D:\\Games');
  assert.deepEqual(request.source, {
    kind: 'Depot', driverKey: 'depot', scope: '', externalKey: '620', label: null, manifestHash: null,
  });
  const game = { canonicalId: 'steam:1', title: 'T' };
  assert.equal(code(() => acquireRequest(game, 'depot', '  ')), 'transfer.badDestination');
  assert.equal(code(() => acquireRequest(game, 'depot', 'games\\here')), 'transfer.badDestination');
  assert.equal(code(() => acquireRequest(game, 'depot', '/srv/games')), null);
});

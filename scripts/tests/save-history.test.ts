import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createMockSync } from '../../src/lib/adapter/mock-sync.ts';
import { ALIAS_ID } from '../../src/lib/adapter/mock-game-sync.ts';
import {
  NEEDS_CORE, needsCore, noticeText, summarize,
} from '../../src/lib/pending-actions-logic.ts';
import {
  PAGE, actionsOf, chipsOf, fetchFraction, groupByDay, hiddenCount, newestFirst, nodeView, reasonText,
  snapshotDevice,
} from '../../src/lib/save-history-logic.ts';
import type { PendingAction, SaveNode } from '../../src/lib/sync-types.ts';
import type { EngineEvent, GameEntity } from '../../src/lib/types.ts';

const NOW = new Date(2026, 11, 16, 12, 0);
const at = (days: number, hour = 10) => new Date(2026, 11, 16 - days, hour, 0).toISOString();

const node = (over: Partial<SaveNode> = {}): SaveNode => ({
  saveId: 's', parents: [], deviceId: 'dev-desktop', deviceName: 'Desktop', savedAt: at(0), label: null,
  reason: null, sizeBytes: 14_000_000, playtimeSeconds: 3_660, conflict: false, isHead: false,
  headOf: [], blobsLocal: true, ...over,
});

test('nodes are newest first and equal times keep the engine order', () => {
  const list = [node({ saveId: 'a', savedAt: at(2) }), node({ saveId: 'b', savedAt: at(0) }),
    node({ saveId: 'c', savedAt: at(0) })];
  assert.deepEqual(newestFirst(list).map((n) => n.saveId), ['b', 'c', 'a']);
});

test('days are grouped Today, Yesterday, then by date, and only the first page is shown', () => {
  const list = [node({ saveId: 'a', savedAt: at(0, 9) }), node({ saveId: 'b', savedAt: at(0, 15) }),
    node({ saveId: 'c', savedAt: at(1) }), node({ saveId: 'd', savedAt: at(5) })];
  const groups = groupByDay(list, 'dev-desktop', NOW);
  assert.deepEqual(groups.map((g) => g.label), ['Today', 'Yesterday', '11 Dec 2026']);
  assert.deepEqual(groups[0]?.items.map((v) => v.node.saveId), ['b', 'a']);
  assert.equal(groupByDay(list, null, NOW, 2).flatMap((g) => g.items).length, 2);
  assert.equal(hiddenCount(45, PAGE), 25);
  assert.equal(hiddenCount(3, PAGE), 0);
});

test('chips: Current, Conflict and the device a save is only on', () => {
  const here = chipsOf(node({ isHead: true, conflict: true }), 'dev-desktop');
  assert.deepEqual(here.map((c) => c.text), ['Current', 'Conflict']);
  const remote = chipsOf(node({ deviceId: 'dev-deck', deviceName: 'Steam Deck', blobsLocal: false }), 'dev-desktop');
  assert.deepEqual(remote.map((c) => c.text), ['On Steam Deck only']);
  const own = chipsOf(node({ blobsLocal: false }), 'dev-desktop');
  assert.equal(own[0]?.text, 'On another device only');
});

test('a node view names the device, reads the label before the reason, and flags a fetch', () => {
  const mine = nodeView(node({ reason: 'exit' }), 'dev-desktop');
  assert.equal(mine.device, 'This device');
  assert.equal(mine.note, 'After playing');
  assert.equal(mine.playtime, '1h 01m');
  assert.equal(mine.needsFetch, false);
  const theirs = nodeView(node({ deviceId: 'dev-deck', deviceName: ' Steam Deck ', label: 'Before boss', blobsLocal: false }), 'dev-desktop');
  assert.equal(theirs.device, 'Steam Deck');
  assert.equal(theirs.note, 'Before boss');
  assert.equal(theirs.needsFetch, true);
  assert.equal(nodeView(node({ deviceId: 'x', deviceName: null }), 'dev-desktop').device, 'Another device');
  assert.equal(reasonText('odd'), 'odd');
  assert.equal(reasonText(null), null);
});

test('only a node that is not here offers Download; every node can be restored', () => {
  assert.deepEqual(actionsOf(node()), { restore: true, download: false });
  assert.deepEqual(actionsOf(node({ blobsLocal: false })), { restore: true, download: true });
  assert.equal(fetchFraction(50, 200), 0.25);
  assert.equal(fetchFraction(5, 0), 0);
  assert.equal(fetchFraction(300, 200), 1);
});

test('a snapshot names its device only when the device is known', () => {
  const devices = [{ deviceId: 'a', name: 'Desktop', isThisDevice: true }, { deviceId: 'b', name: 'Deck', isThisDevice: false }];
  assert.equal(snapshotDevice(devices, 'a'), 'This device');
  assert.equal(snapshotDevice(devices, 'b'), 'Deck');
  assert.equal(snapshotDevice(devices, 'preview'), null);
  assert.equal(snapshotDevice(devices, null), null);
});

test('pending launch options: the notice, the summary and the needsCore code', () => {
  const item = (name: string, from: string | null): PendingAction => ({
    actionId: name, action: { name, isPrimary: false, executable: 'tools/trainer.exe', arguments: ['-x', '1'] },
    fromDeviceId: null, fromDeviceName: from, reason: 'new',
  });
  assert.equal(noticeText([item('a', 'Steam Deck')]), 'Launch options from Steam Deck');
  assert.equal(noticeText([item('a', 'Steam Deck'), item('b', null)]), 'Launch options from Steam Deck and another device');
  assert.equal(summarize(item('a', null).action), 'tools/trainer.exe -x 1');
  assert.equal(summarize({ name: 'n', isPrimary: false }), 'No command');
  assert.equal(needsCore({ code: NEEDS_CORE }), true);
  assert.equal(needsCore({ code: 'sync.actionNotPending' }), false);
});

function rig(list: GameEntity[]) {
  const events: EngineEvent[] = [];
  const api = createMockSync({ games: () => list, emit: (event) => void events.push(event), empty: false });
  return { api, events };
}

test('mock: a fetch of a save on another device reports progress in steps, then it is local', async () => {
  const { api, events } = rig([{ id: 'game-0' } as GameEntity]);
  await api.fetchSave('game-0', 'sv-3');
  const progress = events.filter((e) => e.type === 'saveFetchProgress');
  assert.ok(progress.length > 1);
  const last = progress.at(-1);
  assert.ok(last?.type === 'saveFetchProgress' && last.bytesDone === last.bytesTotal);
  assert.ok((await api.saveNodes('game-0')).every((n) => n.blobsLocal));
});

test('mock: splitAlias shows the merged record apart; a record with no alias is sync.notAnAlias', async () => {
  const merged = { id: 'g', title: 'Saffron', aliases: [ALIAS_ID], state: 'Installed', capabilities: { canPlay: true } } as unknown as GameEntity;
  const list = [merged];
  const { api, events } = rig(list);
  const apart = await api.splitAlias(ALIAS_ID);
  assert.equal(apart.id, ALIAS_ID);
  assert.equal(apart.state, 'Available');
  assert.equal(merged.aliases, undefined);
  assert.equal(list.length, 2);
  assert.deepEqual(events.filter((e) => e.type === 'gameChanged').length, 2);
  const again = await api.splitAlias(ALIAS_ID).then(() => null, (e: { code: string }) => e.code);
  assert.equal(again, 'sync.notAnAlias');
});

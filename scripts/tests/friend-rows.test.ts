import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  ONLINE_HINT, PRESENCE_ORDER, cleanText, fingerprintOf, groupRows, rowsFrom, safeAccent, sortFriendRows,
} from '../../src/lib/friend-rows.ts';
import type { FriendDocuments, FriendDto, FriendState } from '../../src/lib/friends-types.ts';
import { ACCENT_SWATCHES } from '../../src/lib/styles/accents.ts';

const NOW = Date.UTC(2026, 11, 16, 12);
const HOUR = 3_600_000;

function dto(userId: string, patch: Partial<FriendDto> = {}): FriendDto {
  return {
    userId, fingerprint: fingerprintOf(userId), state: 'friend', online: false, addedAtMs: NOW, devices: [], ...patch,
  };
}

const named = (name: string, extra: Partial<FriendDto> = {}) => ({ displayName: name, ...extra });

const rowsOf = (list: FriendDto[], docs: Record<string, FriendDocuments> = {}) =>
  rowsFrom(list, new Map(Object.entries(docs)), NOW);

test('cleanText strips control and bidi characters and trims', () => {
  assert.equal(cleanText('  Wren\u202e Alder\u2066field\u200f\u0007 \n'), 'Wren Alderfield');
  assert.equal(cleanText('Wren\u061c Alder\u2028field\u2029'), 'Wren Alderfield');
  assert.equal(cleanText('\u202a\u202b\u202c\u202d\u2069'), '');
});

test('safeAccent keeps only the known shape', () => {
  assert.equal(safeAccent(ACCENT_SWATCHES[0]!.hex), ACCENT_SWATCHES[0]!.hex);
  for (const bad of ['red', 'url(x)', '#' + '12345', '#' + 'ABCDEF', 42, null, undefined]) assert.equal(safeAccent(bad), null);
});

test('two friends with one name both show a fingerprint; a unique one does not', () => {
  const rows = rowsOf([
    dto('aaaa1', named('Wren')), dto('bbbb2', named(' wren ')), dto('cccc3', named('Pip')),
  ]);
  assert.deepEqual(rows.map((row) => row.showFingerprint), [true, true, false]);
  assert.equal(rows[0]!.fingerprint, 'AAAA');
});

test('incoming and outgoing always show a fingerprint; a nickname ends the shared name', () => {
  const rows = rowsOf([
    dto('aaaa1', named('Solo', { state: 'incoming' })), dto('bbbb2', named('Solo2', { state: 'outgoing' })),
    dto('cccc3', named('Wren', { nickname: 'Cousin' })), dto('dddd4', named('Wren')),
  ]);
  assert.deepEqual(rows.map((row) => row.showFingerprint), [true, true, false, false]);
  assert.equal(rows[2]!.label, 'Cousin');
});

test('no profile yet reads New friend; names come from the dto or the profile document', () => {
  const docs = { aaaa1: { viaRelay: false, profile: { displayName: 'From doc', statusText: 'hi\u202e', storeIds: [], version: '1', issuedAtMs: 1, receivedAtMs: 1, accent: 'red' } } };
  const rows = rowsOf([dto('zzzz9'), dto('aaaa1')], docs);
  assert.equal(rows[0]!.name, 'New friend');
  assert.equal(rows[1]!.name, 'From doc');
  assert.equal(rows[1]!.statusText, 'hi');
  assert.equal(rows[1]!.accent, null);
});

test('presence: a private run (online, no game) is plain online; in game and away text', () => {
  const rows = rowsOf([
    dto('aaaa1', { online: true }),
    dto('bbbb2', { online: true, inGame: { canonicalId: 'x', name: 'Moss' } }),
    dto('cccc3', { lastSeenMs: NOW - 3 * 24 * HOUR }),
    dto('dddd4'),
    dto('eeee5', { inGame: { canonicalId: 'x', name: 'Stale' } }),
  ]);
  assert.deepEqual(rows.map((row) => row.presence), ['online', 'inGame', 'away', 'away', 'away']);
  assert.deepEqual(rows.map((row) => row.lastSeenText), ['Online', 'In game: Moss', 'Last seen 3 d ago', 'Not seen yet', 'Not seen yet']);
  assert.equal(rows[0]!.game, null);
  assert.equal(rows[4]!.game, null);
});

test('order: in game first (the conductor ruling), then online, then away by last seen, then label', () => {
  assert.deepEqual(PRESENCE_ORDER, ['inGame', 'online', 'away']);
  const sorted = sortFriendRows(rowsOf([
    dto('a1', named('Zed', { lastSeenMs: NOW - HOUR })),
    dto('b2', named('Ada', { online: true })),
    dto('c3', named('Bea', { lastSeenMs: NOW - 2 * HOUR })),
    dto('d4', named('Max', { online: true, inGame: { canonicalId: 'g', name: 'Game' } })),
    dto('e5', named('Cy', { online: true })),
    dto('f6', named('Never')),
  ]));
  assert.deepEqual(sorted.map((row) => row.label), ['Max', 'Ada', 'Cy', 'Zed', 'Bea', 'Never']);
});

test('groupRows splits by state', () => {
  const states: FriendState[] = ['friend', 'incoming', 'outgoing', 'blocked', 'friend'];
  const groups = groupRows(rowsOf(states.map((state, i) => dto(`u${i}u`, named(`P${i}`, { state })))));
  assert.deepEqual(
    [groups.friends.length, groups.incoming.length, groups.outgoing.length, groups.blocked.length],
    [2, 1, 1, 1],
  );
});

test('a pending rotation reaches the row', () => {
  const [row] = rowsOf([dto('aaaa1', { pendingRotation: { newUserId: 'newid', atMs: 5 } })]);
  assert.deepEqual(row!.pendingRotation, { newUserId: 'newid', atMs: 5 });
});

test('ONLINE_HINT wording', () => {
  assert.equal(ONLINE_HINT, 'Connected now, or heard from in the last 5 minutes');
});

test('a friend profile with avatarHash and receivedAtMs maps to the row', () => {
  const docs: Record<string, FriendDocuments> = {
    aaaa1: {
      viaRelay: false,
      updatedAtMs: NOW,
      profile: {
        version: '1', issuedAtMs: 1, displayName: 'Pip', statusText: 'hi', avatarHash: 'abc', storeIds: [], receivedAtMs: NOW,
      },
      presence: { lastSeenMs: NOW - HOUR, devices: [{ type: 'laptop', state: 'offline' }], receivedAtMs: NOW },
    },
  };
  const [row] = rowsOf([dto('aaaa1')], docs);
  assert.deepEqual(
    [row!.name, row!.avatarHash, row!.statusText, row!.lastSeenMs, row!.updatedAtMs, row!.deviceTypes],
    ['Pip', 'abc', 'hi', NOW - HOUR, NOW, ['laptop']],
  );
});

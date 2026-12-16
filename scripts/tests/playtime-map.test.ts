import assert from 'node:assert/strict';
import { test } from 'node:test';
import { dayTotals, deviceChoices, playtimeByDay, playtimeWindow, validDevice } from '../../src/lib/playtime-map.ts';
import { mockPlaytime } from '../../src/lib/mock/stats.ts';

const row = (date: string, seconds: number, gameId = 'a') => ({ date, gameId, seconds });
const dates = ['2026-12-10', '2026-12-11', '2026-12-12'];

test('two games on the same date are summed', () => {
  const days = playtimeByDay([row('2026-12-11', 600, 'a'), row('2026-12-11', 1200, 'b')], dates);
  assert.deepEqual(days[1], { date: '2026-12-11', minutes: 30 });
});

test('days without play are zero-filled and in order', () => {
  const days = playtimeByDay([row('2026-12-12', 60)], dates);
  assert.deepEqual(days.map((d) => d.minutes), [0, 0, 1]);
  assert.deepEqual(days.map((d) => d.date), dates);
});

test('dates outside the window are dropped', () => {
  const days = playtimeByDay([row('2026-01-01', 3600)], dates);
  assert.equal(days.length, 3);
  assert.ok(days.every((d) => d.minutes === 0));
});

test('seconds round to the nearest minute', () => {
  const days = playtimeByDay([row('2026-12-10', 89), row('2026-12-11', 91)], dates);
  assert.deepEqual(days.map((d) => d.minutes), [1, 2, 0]);
});

test('the window has `days` dates ending today and an offset matching the zone', () => {
  const now = new Date(2026, 11, 15, 13, 30);
  const w = playtimeWindow(now);
  assert.equal(w.dates.length, 365);
  assert.equal(w.dates[364], '2026-12-15');
  assert.ok(new Date(w.from) < new Date(w.to));
  assert.equal(w.utcOffsetMinutes, -now.getTimezoneOffset());
  assert.equal(playtimeWindow(now, 3).dates.join(), '2026-12-13,2026-12-14,2026-12-15');
});

test('totals are the minutes and the days played', () => {
  assert.deepEqual(dayTotals([{ date: 'a', minutes: 30 }, { date: 'b', minutes: 0 }, { date: 'c', minutes: 90 }]), { minutes: 120, active: 2 });
});

test('the device picker needs two devices, offers All devices first, and marks this one', () => {
  const one = [{ deviceId: 'a', name: 'Desktop', isThisDevice: true }];
  assert.deepEqual(deviceChoices(one), []);
  const two = [...one, { deviceId: 'b', name: 'Steam Deck', isThisDevice: false }];
  assert.deepEqual(deviceChoices(two), [
    { id: null, label: 'All devices' }, { id: 'a', label: 'Desktop (this device)' }, { id: 'b', label: 'Steam Deck' },
  ]);
});

test('a picked device that left the list falls back to All devices', () => {
  const two = [
    { deviceId: 'a', name: 'Desktop', isThisDevice: true }, { deviceId: 'b', name: 'Steam Deck', isThisDevice: false },
  ];
  assert.equal(validDevice('b', two), 'b');
  assert.equal(validDevice('b', two.slice(0, 1)), null);
  assert.equal(validDevice('zz', two), null);
  assert.equal(validDevice(null, two), null);
});

test('the mock splits the year between the two devices, and an unknown device has none', () => {
  const all = mockPlaytime().days;
  const desktop = mockPlaytime('dev-desktop').days;
  const deck = mockPlaytime('dev-deck').days;
  assert.ok(all.some((d) => d.minutes > 0));
  assert.deepEqual(all.map((d) => d.minutes), desktop.map((d, i) => d.minutes + (deck[i]?.minutes ?? 0)));
  assert.ok(desktop.some((d) => d.minutes > 0) && deck.some((d) => d.minutes > 0));
  assert.ok(mockPlaytime('dev-nope').days.every((d) => d.minutes === 0));
});

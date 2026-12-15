import assert from 'node:assert/strict';
import { test } from 'node:test';
import { playtimeByDay, playtimeWindow } from '../../src/lib/playtime-map.ts';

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

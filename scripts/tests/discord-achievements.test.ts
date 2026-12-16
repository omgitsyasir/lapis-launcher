import assert from 'node:assert/strict';
import { test } from 'node:test';
import { defaultDiscord } from '../../src/lib/discord-defaults.ts';
import { achievementsText, renderTemplate } from '../../src/lib/discord-preview.ts';
import { EXAMPLE_SAMPLE } from '../../src/lib/discord-sample.ts';

/** The shared case table for `{achievements}`: `lapis-discord` mirrors it. `null` means the
 *  variable is empty and leaves no separator behind. */
export const ACHIEVEMENT_CASES: { name: string; counts: unknown; text: string | null }[] = [
  { name: 'some unlocked', counts: { unlocked: 12, total: 40 }, text: '12/40' },
  { name: 'none unlocked', counts: { unlocked: 0, total: 40 }, text: '0/40' },
  { name: 'all unlocked', counts: { unlocked: 40, total: 40 }, text: '40/40' },
  { name: 'no achievements at all', counts: { unlocked: 0, total: 0 }, text: null },
  { name: 'total missing', counts: { unlocked: 3 }, text: null },
  { name: 'unlocked missing', counts: { total: 40 }, text: null },
  { name: 'nothing known', counts: undefined, text: null },
  { name: 'not whole numbers', counts: { unlocked: 1.5, total: 4 }, text: null },
  { name: 'negative', counts: { unlocked: -1, total: 4 }, text: null },
];

for (const row of ACHIEVEMENT_CASES) {
  test(`{achievements}: ${row.name}`, () => {
    assert.equal(achievementsText(row.counts as never), row.text);
  });
}

test('the preview renders {achievements} as 12/40 and drops it when empty', () => {
  const settings = defaultDiscord();
  const sample = { ...EXAMPLE_SAMPLE, achievements: { unlocked: 12, total: 40 } };
  assert.equal(renderTemplate('{title} \u00b7 {achievements}', settings, sample), 'Your game \u00b7 12/40');
  const none = { ...sample, achievements: { unlocked: 0, total: 0 } };
  assert.equal(renderTemplate('{title} \u00b7 {achievements}', settings, none), 'Your game');
});

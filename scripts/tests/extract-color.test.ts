import assert from 'node:assert/strict';
import { test } from 'node:test';
import { dominantSeed, dominantSeeds } from '../../src/lib/theme/extract-color.ts';

function pixels(...colors: [number, number, number][]): Uint8ClampedArray {
  const data = new Uint8ClampedArray(colors.length * 400);
  colors.forEach(([r, g, b], block) => {
    for (let i = 0; i < 100; i += 1) data.set([r, g, b, 255], (block * 100 + i) * 4);
  });
  return data;
}

test('two different hues give two seeds, strongest first', () => {
  const seeds = dominantSeeds(pixels([230, 40, 40], [230, 40, 40], [40, 80, 230]));
  assert.equal(seeds.length, 2);
  assert.ok(seeds[0]!.h < 60 || seeds[0]!.h > 330, `red first, got ${seeds[0]!.h}`);
  assert.ok(seeds[1]!.h > 230 && seeds[1]!.h < 290, `blue second, got ${seeds[1]!.h}`);
});

test('one hue gives one seed', () => {
  const seeds = dominantSeeds(pixels([230, 40, 40], [200, 30, 50]));
  assert.equal(seeds.length, 1);
});

test('a faint second hue is ignored', () => {
  const data = pixels(...Array.from({ length: 10 }, () => [230, 40, 40] as [number, number, number]), [40, 80, 230]);
  assert.equal(dominantSeeds(data).length, 1);
});

test('grey art returns none', () => {
  const data = pixels([128, 128, 128], [20, 20, 20], [240, 240, 240]);
  assert.deepEqual(dominantSeeds(data), []);
  assert.equal(dominantSeed(data), null);
});

test('dominantSeed is the first of dominantSeeds', () => {
  const data = pixels([230, 40, 40], [40, 80, 230]);
  assert.deepEqual(dominantSeed(data), dominantSeeds(data)[0]);
});

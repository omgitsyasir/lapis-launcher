import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  copyableJoinCode, countdown, formatJoinCode, identityErrorText, isCompleteJoinCode, normaliseJoinCode,
} from '../../src/lib/join-code.ts';

const ONE = "1 isn't used. Is it I or L?";
const OTHER = 'Only letters and the digits 2 to 7 are used.';

const CASES: [string, string, string, string?][] = [
  ['lower case', 'abcde', 'ABCDE'],
  ['spaces', 'ab cd e', 'ABCDE'],
  ['dashes', 'abcde-fghjk', 'ABCDEFGHJK'],
  ['0 becomes O', '0K2', 'OK2'],
  ['8 becomes B', '8K2', 'BK2'],
  ['1 is refused', 'A1B', 'AB', ONE],
  ['9 is refused', 'A9B', 'AB', OTHER],
  ['punctuation is refused', 'A.B', 'AB', OTHER],
  ['the 11th character is dropped', 'ABCDEFGHJKL', 'ABCDEFGHJK'],
  ['paste with noise', ' k7qmz-3xr5t ', 'K7QMZ3XR5T'],
];

for (const [name, input, value, hint] of CASES) {
  test(`normalise: ${name}`, () => {
    const got = normaliseJoinCode(input);
    assert.equal(got.value, value);
    assert.equal(got.hint, hint);
  });
}

test('format inserts the dash after 5', () => {
  assert.equal(formatJoinCode('ABCDE'), 'ABCDE');
  assert.equal(formatJoinCode('ABCDEF'), 'ABCDE-F');
  assert.equal(formatJoinCode('ABCDEFGHJK'), 'ABCDE-FGHJK');
  assert.equal(formatJoinCode('ABCDE-FGHJK'), 'ABCDE-FGHJK');
});

test('complete means ten valid characters', () => {
  assert.equal(isCompleteJoinCode('ABCDEFGHJK'), true);
  assert.equal(isCompleteJoinCode('ABCDEFGHJ'), false);
  assert.equal(isCompleteJoinCode('ABCDEFGHJ1'), false);
});

test('copy has no dash, countdown is m:ss', () => {
  assert.equal(copyableJoinCode('ABCDE-FGHJK'), 'ABCDEFGHJK');
  assert.equal(countdown(15 * 60_000), '15:00');
  assert.equal(countdown(61_500), '1:02');
  assert.equal(countdown(-5), '0:00');
});

test('error wording: one message for a bad kit', () => {
  assert.match(identityErrorText({ code: 'identity.badKit', message: 'x' }), /kit or passphrase didn't work/);
  assert.equal(identityErrorText({ code: 'other', message: 'plain' }), 'plain');
});

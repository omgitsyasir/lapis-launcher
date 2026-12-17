// Runs the shared fixture the Rust validator also reads, so the two cannot drift.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import {
  checkDiscovery, checkRelay, checkStun, describeRelayCap, listProblem, maskEntry, normalizeList,
  joinNames, relayChoices, sameList, stunOperators, type EntryCheck,
} from '../../src/lib/connection-logic.ts';

const fixture = JSON.parse(
  readFileSync(new URL('./fixtures/connection-entries.json', import.meta.url), 'utf8'),
) as Record<string, { valid: string[]; invalid: string[] }>;

const checks: Record<string, EntryCheck> = { stun: checkStun, discovery: checkDiscovery, relays: checkRelay };

for (const [kind, check] of Object.entries(checks)) {
  test(`${kind}: every valid entry passes`, () => {
    for (const entry of fixture[kind].valid) assert.equal(check(entry), null, entry);
  });
  test(`${kind}: every invalid entry gets a one-line problem`, () => {
    for (const entry of fixture[kind].invalid) {
      const problem = check(entry);
      assert.ok(problem && !problem.includes('\n'), entry);
    }
  });
}

test('a problem never shows a token value', () => {
  const entry = 'relay://relay.example.net:22067/?token=hunter2-secret';
  assert.ok(!checkRelay(entry)?.includes('hunter2'));
  assert.ok(!listProblem([entry], checkRelay)?.includes('hunter2'));
  assert.equal(maskEntry('relay://h:1/?id=A&token=abc&x=1'), 'relay://h:1/?id=A&token=...&x=1');
  assert.equal(maskEntry('bad server relay://h:1/?Token=abc refused'), 'bad server relay://h:1/?Token=... refused');
});

test('an entry over 300 characters or a ninth entry is refused', () => {
  assert.ok(checkStun(`${'a'.repeat(300)}.example.net:3478`));
  const nine = Array.from({ length: 9 }, (_, at) => `stun${at}.example.net:3478`);
  assert.ok(listProblem(nine, checkStun)?.includes('At most 8'));
  assert.equal(listProblem(nine.slice(0, 8), checkStun), null);
});

test('syncthing hosts are refused for discovery and relays', () => {
  assert.ok(checkDiscovery('https://discovery.syncthing.net/?id=A')?.includes('Syncthing'));
  assert.ok(checkRelay('relay://r.relays.syncthing.net:22067/?id=A')?.includes('Syncthing'));
});

test('normalizeList trims, drops blanks and duplicates ignoring case', () => {
  assert.deepEqual(normalizeList([' a:1 ', '', 'A:1', 'b:2']), ['a:1', 'b:2']);
  assert.ok(sameList(['a:1', ' b:2'], ['a:1', 'B:2', 'b:2']) === false);
  assert.ok(sameList(['a:1', 'b:2 '], ['a:1', 'b:2']));
});

test('the relay choices are 0.5, 1, 2, 5, 10 MB/s and Unlimited', () => {
  assert.deepEqual(relayChoices.map((c) => c.label), ['0.5 MB/s', '1 MB/s', '2 MB/s', '5 MB/s', '10 MB/s', 'Unlimited']);
  assert.equal(describeRelayCap(0), 'Unlimited');
  assert.equal(describeRelayCap(1_000_000), '1 MB/s');
  assert.equal(describeRelayCap(3_000_000), '3 MB/s');
});

test('STUN operators: known names for the defaults, the host for a custom entry', () => {
  assert.deepEqual(
    stunOperators(['stun.cloudflare.com:3478', 'stun.l.google.com:19302', 'global.stun.twilio.com:3478']),
    ['Cloudflare', 'Google', 'Twilio'],
  );
  assert.deepEqual(stunOperators(['stun.example.net:3478', '[2001:db8::1]:3478']), ['stun.example.net', '2001:db8::1']);
  assert.equal(joinNames(['Cloudflare', 'Google', 'Twilio']), 'Cloudflare, Google and Twilio');
  assert.equal(joinNames([]), '');
});

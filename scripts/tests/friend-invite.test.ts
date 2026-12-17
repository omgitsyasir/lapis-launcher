import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import {
  DEFAULT_INVITE_TTL_SECONDS, INVITE_TTL_OPTIONS, MAX_INVITE_CHARS, createInviteSender, expiryText, parseInvite,
} from '../../src/lib/friend-invite.ts';
import { MAX_INVITE_TTL_SECONDS, MIN_INVITE_TTL_SECONDS } from '../../src/lib/friends-types.ts';

test('the TTL choices are 1 hour, 1 day and 7 days, none above core limit, 1 day the default', () => {
  assert.deepEqual(INVITE_TTL_OPTIONS.map((item) => item.label), ['1 hour', '1 day', '7 days']);
  for (const item of INVITE_TTL_OPTIONS) {
    assert.ok(item.seconds <= MAX_INVITE_TTL_SECONDS && item.seconds >= MIN_INVITE_TTL_SECONDS);
  }
  assert.equal(DEFAULT_INVITE_TTL_SECONDS, 86_400);
  assert.ok(INVITE_TTL_OPTIONS.some((item) => item.seconds === DEFAULT_INVITE_TTL_SECONDS));
});

test('parseInvite trims a link and a bare payload and leaves them otherwise as they are', () => {
  const link = 'lapis://friend?v=1&i=bGFwaXMtZnJpZW5k%2B';
  assert.deepEqual(parseInvite(`  ${link}\n`), { text: link });
  assert.deepEqual(parseInvite(' some-opaque-payload_9 '), { text: 'some-opaque-payload_9' });
});

test('parseInvite refuses empty, long, pairing and foreign text', () => {
  assert.ok('error' in parseInvite(''));
  assert.ok('error' in parseInvite('   \n '));
  assert.ok('error' in parseInvite('x'.repeat(MAX_INVITE_CHARS + 1)));
  assert.ok(!('error' in parseInvite('x'.repeat(MAX_INVITE_CHARS))));
  const pairing = 'That is a device pairing link, not a friend invite.';
  assert.deepEqual(parseInvite('lapis://pair?v=1&id=x'), { error: pairing });
  assert.deepEqual(parseInvite('D-ABCD-1234'), { error: pairing });
  assert.deepEqual(parseInvite('d-abcd'), { error: pairing });
  assert.ok('error' in parseInvite('https://example.test/invite'));
  assert.ok('error' in parseInvite('ftp://example.test/x'));
});

test('expiryText counts down and then says Expired', () => {
  const now = 1_000_000;
  assert.equal(expiryText(now + 23.5 * 3_600_000, now), 'Expires in 23 h');
  assert.equal(expiryText(now + 5 * 60_000 + 1, now), 'Expires in 5 min');
  assert.equal(expiryText(now + 30_000, now), 'Expires in under a minute');
  assert.equal(expiryText(now + 7 * 86_400_000, now), 'Expires in 7 d');
  assert.equal(expiryText(now, now), 'Expired');
  assert.equal(expiryText(now - 5, now), 'Expired');
});

test('accept dialog forgets the invite secret on close', async () => {
  const calls: string[] = [];
  const sender = createInviteSender(async (input) => void calls.push(input), () => false);
  await sender.send('secret');
  await sender.retry();
  sender.forget();
  assert.equal(sender.retry(), undefined);
  assert.deepEqual(calls, ['secret', 'secret']);
  const dialog = readFileSync('src/lib/components/friends/AcceptInviteDialog.svelte', 'utf8');
  assert.match(dialog, /onclose=\{forget\}/);
  assert.match(dialog, /function forget\(\)[^}]*text = '';[^}]*sender\.forget\(\);/);
});

test('accept dialog Try again sends once on a double click', () => {
  let busy = false;
  let calls = 0;
  const sender = createInviteSender(() => new Promise<void>(() => void calls++), () => busy);
  void sender.send('code');
  calls = 0;
  const click = () => {
    const call = sender.retry();
    busy = true;
    return call;
  };
  assert.ok(click());
  assert.equal(click(), undefined);
  assert.equal(calls, 1);
  const dialog = readFileSync('src/lib/components/friends/AcceptInviteDialog.svelte', 'utf8');
  assert.match(dialog, /\(\) => friendInvites\.busy/);
  assert.match(dialog, /settle\(sender\.retry\(\)\)/);
});

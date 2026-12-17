import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { failTransport, friendsOptionsFromSearch } from '../../src/lib/adapter/mock-friend-events.ts';
import { friendErrorText, rotationChangedText, rotationErrorText, transportFailedView } from '../../src/lib/friend-errors.ts';

const failed = (data: unknown) => ({ code: 'friends.transportFailed', message: 'engine words', data });

test('transportFailed retryable offers Try again', () => {
  const error = failed({ code: 'friends.busy', retryable: true });
  assert.deepEqual(transportFailedView(error), {
    text: 'Could not reach your friend right now. Try again in a moment.', retry: true, detail: 'friends.busy',
  });
  assert.equal(friendErrorText(error), transportFailedView(error).text);
});

test('transportFailed not retryable has no retry and keeps the code out of the text', () => {
  const error = failed({ code: 'friends.pair-failed', retryable: false });
  const view = transportFailedView(error);
  assert.deepEqual(view, { text: 'The friends extension could not do this.', retry: false, detail: 'friends.pair-failed' });
  assert.equal(friendErrorText(error), view.text);
  assert.ok(!view.text.includes('pair-failed'));
  // Without data there is nothing to retry and nothing to detail.
  assert.deepEqual(transportFailedView(failed(undefined)), { text: view.text, retry: false, detail: null });
});

test('rotationMismatch text names the new fingerprint', () => {
  assert.equal(
    rotationChangedText('Pip', 'q7xkabcdef'),
    "Pip's new ID changed again, to Q7XK. Check it with them, then accept.",
  );
});

test('invite dialogs: Try again only when retryable, the code only behind Details', () => {
  const view = (flag: string) => {
    try {
      failTransport(friendsOptionsFromSearch(`?friends=${flag}`));
    } catch (error) {
      return transportFailedView(error as { data?: unknown });
    }
    return assert.fail('the flag did not fail');
  };
  assert.deepEqual([view('transport-fail').retry, view('transport-fail').detail], [true, 'friends.busy']);
  assert.deepEqual([view('transport-fail-pair').retry, view('transport-fail-pair').detail], [false, 'friends.pair-failed']);
  for (const name of ['InviteDialog', 'AcceptInviteDialog']) {
    const source = readFileSync(`src/lib/components/friends/${name}.svelte`, 'utf8');
    assert.match(source, /transportFailedView\(error\)/, name);
    assert.match(source, /code=\{view\.detail \?\? undefined\}/, name);
    assert.match(source, /fixLabel=\{view\.retry \? 'Try again' : undefined\}/, name);
  }
  // ProblemRow keeps the code inside a closed Details.
  const row = readFileSync('src/lib/components/patterns/ProblemRow.svelte', 'utf8');
  assert.match(row, /<details>\s*<summary>Details<\/summary>[\s\S]*\{code\}[\s\S]*<\/details>/);
});

test('rotation retry claims a new ID only when the re-read shows one', () => {
  const error = { code: 'friends.rotationMismatch', message: 'engine words' };
  assert.equal(rotationErrorText('Pip', 'aaaa1111', 'q7xkabcdef', error), rotationChangedText('Pip', 'q7xkabcdef'));
  // The re-read failed, so the row still holds the ID that was sent.
  assert.equal(rotationErrorText('Pip', 'aaaa1111', 'aaaa1111', error), 'engine words');
  const notice = readFileSync('src/lib/components/friends/RotationNotice.svelte', 'utf8');
  assert.match(notice, /rotationErrorText\(row\.label, friendActions\.rotationSent\[row\.userId\], shown, error\)/);
  const store = readFileSync('src/lib/stores/friend-actions.svelte.ts', 'utf8');
  assert.match(store, /this\.rotationSent\[oldUserId\] = newUserId;/);
});

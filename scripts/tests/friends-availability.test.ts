import assert from 'node:assert/strict';
import { test } from 'node:test';
import { needsBeta12 } from '../../src/lib/core-gate.ts';
import { friendsAvailability } from '../../src/lib/friends-availability.ts';

test('needsCore is later, other errors are errors', async () => {
  const gated = await needsBeta12().catch((error: unknown) => error);
  assert.equal(friendsAvailability(gated), 'later');
  assert.equal(friendsAvailability({ code: 'identity.none', message: 'x' }), 'error');
  assert.equal(friendsAvailability(null), 'ready');
});
